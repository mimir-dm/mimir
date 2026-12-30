//! Catalog Source Data Access Layer
//!
//! Database operations for catalog sources.

use crate::models::catalog::{CatalogSource, NewCatalogSource, UpdateCatalogSource};
use crate::schema::catalog_sources;
use diesel::prelude::*;
use diesel::SqliteConnection;

/// Insert a new catalog source.
///
/// Returns the inserted source code on success.
pub fn insert_source(
    conn: &mut SqliteConnection,
    source: &NewCatalogSource,
) -> QueryResult<String> {
    diesel::insert_into(catalog_sources::table)
        .values(source)
        .execute(conn)?;

    Ok(source.code.to_string())
}

/// Insert multiple catalog sources in a batch.
pub fn insert_sources(
    conn: &mut SqliteConnection,
    sources: &[NewCatalogSource],
) -> QueryResult<usize> {
    diesel::insert_into(catalog_sources::table)
        .values(sources)
        .execute(conn)
}

/// Get a catalog source by its code.
pub fn get_source(conn: &mut SqliteConnection, code: &str) -> QueryResult<CatalogSource> {
    catalog_sources::table.find(code).first(conn)
}

/// Get a catalog source by its code, returning None if not found.
pub fn get_source_optional(
    conn: &mut SqliteConnection,
    code: &str,
) -> QueryResult<Option<CatalogSource>> {
    catalog_sources::table.find(code).first(conn).optional()
}

/// List all catalog sources.
pub fn list_sources(conn: &mut SqliteConnection) -> QueryResult<Vec<CatalogSource>> {
    catalog_sources::table
        .order(catalog_sources::name.asc())
        .load(conn)
}

/// List only enabled catalog sources.
pub fn list_enabled_sources(conn: &mut SqliteConnection) -> QueryResult<Vec<CatalogSource>> {
    catalog_sources::table
        .filter(catalog_sources::enabled.eq(1))
        .order(catalog_sources::name.asc())
        .load(conn)
}

/// Set the enabled status for a catalog source.
pub fn set_enabled(conn: &mut SqliteConnection, code: &str, enabled: bool) -> QueryResult<usize> {
    let update = UpdateCatalogSource::set_enabled(enabled);
    diesel::update(catalog_sources::table.find(code))
        .set(&update)
        .execute(conn)
}

/// Delete a catalog source by its code.
///
/// Note: This will fail if there are entities referencing this source.
/// Use `delete_source_cascade` to delete all entities first.
pub fn delete_source(conn: &mut SqliteConnection, code: &str) -> QueryResult<usize> {
    diesel::delete(catalog_sources::table.find(code)).execute(conn)
}

/// Delete a catalog source and all associated entities.
///
/// This deletes from all entity tables first (monsters, spells, items, etc.),
/// takes the source out of the book choices of campaigns and characters,
/// then deletes the source record. All of it or nothing (MIMIR-T-0752).
pub fn delete_source_cascade(conn: &mut SqliteConnection, code: &str) -> QueryResult<usize> {
    conn.transaction(|conn| delete_source_rows(conn, code))
}

fn delete_source_rows(conn: &mut SqliteConnection, code: &str) -> QueryResult<usize> {
    use crate::schema::{
        actions, backgrounds, books, campaign_sources, catalog_tables, character_sources,
        class_features, classes, conditions, cults, deities, diseases, feats, hazards,
        item_attunement_classes, items, languages, monsters, objects, optional_features, psionics,
        races, rewards, senses, skills, spell_classes, spell_subclasses, spells, subclass_features,
        subclasses, traps, variant_rules, vehicles,
    };

    // Delete from junction tables first (spell_classes, spell_subclasses, item_attunement_classes)
    // These reference spells/items which reference sources

    // Get item IDs for this source to delete attunement classes
    let item_ids: Vec<i32> = items::table
        .filter(items::source.eq(code))
        .select(items::id)
        .load::<Option<i32>>(conn)?
        .into_iter()
        .flatten()
        .collect();

    if !item_ids.is_empty() {
        diesel::delete(
            item_attunement_classes::table
                .filter(item_attunement_classes::item_id.eq_any(&item_ids)),
        )
        .execute(conn)?;
    }

    // Get spell IDs for this source to delete spell classes/subclasses
    let spell_ids: Vec<i32> = spells::table
        .filter(spells::source.eq(code))
        .select(spells::id)
        .load::<Option<i32>>(conn)?
        .into_iter()
        .flatten()
        .collect();

    if !spell_ids.is_empty() {
        diesel::delete(spell_classes::table.filter(spell_classes::spell_id.eq_any(&spell_ids)))
            .execute(conn)?;

        diesel::delete(
            spell_subclasses::table.filter(spell_subclasses::spell_id.eq_any(&spell_ids)),
        )
        .execute(conn)?;
    }

    // Also delete spell_classes and spell_subclasses that reference this source directly
    diesel::delete(spell_classes::table.filter(spell_classes::source.eq(code))).execute(conn)?;
    diesel::delete(spell_subclasses::table.filter(spell_subclasses::source.eq(code)))
        .execute(conn)?;

    // Delete from all entity tables
    diesel::delete(actions::table.filter(actions::source.eq(code))).execute(conn)?;
    diesel::delete(backgrounds::table.filter(backgrounds::source.eq(code))).execute(conn)?;
    diesel::delete(books::table.filter(books::source.eq(code))).execute(conn)?;
    diesel::delete(catalog_tables::table.filter(catalog_tables::source.eq(code))).execute(conn)?;
    diesel::delete(class_features::table.filter(class_features::source.eq(code))).execute(conn)?;
    diesel::delete(classes::table.filter(classes::source.eq(code))).execute(conn)?;
    diesel::delete(conditions::table.filter(conditions::source.eq(code))).execute(conn)?;
    diesel::delete(cults::table.filter(cults::source.eq(code))).execute(conn)?;
    diesel::delete(deities::table.filter(deities::source.eq(code))).execute(conn)?;
    diesel::delete(diseases::table.filter(diseases::source.eq(code))).execute(conn)?;
    diesel::delete(feats::table.filter(feats::source.eq(code))).execute(conn)?;
    diesel::delete(hazards::table.filter(hazards::source.eq(code))).execute(conn)?;
    diesel::delete(items::table.filter(items::source.eq(code))).execute(conn)?;
    diesel::delete(languages::table.filter(languages::source.eq(code))).execute(conn)?;
    diesel::delete(monsters::table.filter(monsters::source.eq(code))).execute(conn)?;
    diesel::delete(objects::table.filter(objects::source.eq(code))).execute(conn)?;
    diesel::delete(optional_features::table.filter(optional_features::source.eq(code)))
        .execute(conn)?;
    diesel::delete(psionics::table.filter(psionics::source.eq(code))).execute(conn)?;
    diesel::delete(races::table.filter(races::source.eq(code))).execute(conn)?;
    diesel::delete(rewards::table.filter(rewards::source.eq(code))).execute(conn)?;
    diesel::delete(senses::table.filter(senses::source.eq(code))).execute(conn)?;
    diesel::delete(skills::table.filter(skills::source.eq(code))).execute(conn)?;
    diesel::delete(spells::table.filter(spells::source.eq(code))).execute(conn)?;
    diesel::delete(subclass_features::table.filter(subclass_features::source.eq(code)))
        .execute(conn)?;
    diesel::delete(subclasses::table.filter(subclasses::source.eq(code))).execute(conn)?;
    diesel::delete(traps::table.filter(traps::source.eq(code))).execute(conn)?;
    diesel::delete(variant_rules::table.filter(variant_rules::source.eq(code))).execute(conn)?;
    diesel::delete(vehicles::table.filter(vehicles::source.eq(code))).execute(conn)?;

    // The campaigns and characters that chose this book
    diesel::delete(campaign_sources::table.filter(campaign_sources::source_code.eq(code)))
        .execute(conn)?;
    diesel::delete(character_sources::table.filter(character_sources::source_code.eq(code)))
        .execute(conn)?;

    // Finally delete the source itself
    diesel::delete(catalog_sources::table.find(code)).execute(conn)
}

/// Check if a source exists.
pub fn source_exists(conn: &mut SqliteConnection, code: &str) -> QueryResult<bool> {
    use diesel::dsl::exists;
    use diesel::select;

    select(exists(catalog_sources::table.find(code))).get_result(conn)
}

/// Count all catalog sources.
pub fn count_sources(conn: &mut SqliteConnection) -> QueryResult<i64> {
    catalog_sources::table.count().get_result(conn)
}

/// Count enabled catalog sources.
pub fn count_enabled_sources(conn: &mut SqliteConnection) -> QueryResult<i64> {
    catalog_sources::table
        .filter(catalog_sources::enabled.eq(1))
        .count()
        .get_result(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_connection;

    #[test]
    fn test_insert_and_get_source() {
        let mut conn = test_connection();

        let source =
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z");

        let code = insert_source(&mut conn, &source).expect("Failed to insert");
        assert_eq!(code, "PHB");

        let retrieved = get_source(&mut conn, "PHB").expect("Failed to get");
        assert_eq!(retrieved.code, "PHB");
        assert_eq!(retrieved.name, "Player's Handbook");
        assert_eq!(retrieved.enabled, 1);
    }

    #[test]
    fn test_insert_multiple_sources() {
        let mut conn = test_connection();

        let sources = vec![
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new("MM", "Monster Manual", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new(
                "DMG",
                "Dungeon Master's Guide",
                false,
                "2024-01-20T12:00:00Z",
            ),
        ];

        let count = insert_sources(&mut conn, &sources).expect("Failed to insert");
        assert_eq!(count, 3);

        let all = list_sources(&mut conn).expect("Failed to list");
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn test_list_enabled_sources() {
        let mut conn = test_connection();

        let sources = vec![
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new("MM", "Monster Manual", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new(
                "DMG",
                "Dungeon Master's Guide",
                false,
                "2024-01-20T12:00:00Z",
            ),
        ];
        insert_sources(&mut conn, &sources).expect("Failed to insert");

        let enabled = list_enabled_sources(&mut conn).expect("Failed to list enabled");
        assert_eq!(enabled.len(), 2);
        assert!(enabled.iter().all(|s| s.enabled == 1));
    }

    #[test]
    fn test_set_enabled() {
        let mut conn = test_connection();

        let source =
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z");
        insert_source(&mut conn, &source).expect("Failed to insert");

        // Disable
        set_enabled(&mut conn, "PHB", false).expect("Failed to set enabled");
        let retrieved = get_source(&mut conn, "PHB").expect("Failed to get");
        assert_eq!(retrieved.enabled, 0);

        // Re-enable
        set_enabled(&mut conn, "PHB", true).expect("Failed to set enabled");
        let retrieved = get_source(&mut conn, "PHB").expect("Failed to get");
        assert_eq!(retrieved.enabled, 1);
    }

    #[test]
    fn test_get_source_optional() {
        let mut conn = test_connection();

        let result = get_source_optional(&mut conn, "NONEXISTENT").expect("Failed to query");
        assert!(result.is_none());

        let source =
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z");
        insert_source(&mut conn, &source).expect("Failed to insert");

        let result = get_source_optional(&mut conn, "PHB").expect("Failed to query");
        assert!(result.is_some());
    }

    #[test]
    fn test_source_exists() {
        let mut conn = test_connection();

        assert!(!source_exists(&mut conn, "PHB").expect("Failed to check"));

        let source =
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z");
        insert_source(&mut conn, &source).expect("Failed to insert");

        assert!(source_exists(&mut conn, "PHB").expect("Failed to check"));
    }

    #[test]
    fn test_delete_source() {
        let mut conn = test_connection();

        let source =
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z");
        insert_source(&mut conn, &source).expect("Failed to insert");

        assert!(source_exists(&mut conn, "PHB").expect("Failed to check"));

        delete_source(&mut conn, "PHB").expect("Failed to delete");

        assert!(!source_exists(&mut conn, "PHB").expect("Failed to check"));
    }

    #[test]
    fn test_count_sources() {
        let mut conn = test_connection();

        assert_eq!(count_sources(&mut conn).expect("Failed to count"), 0);

        let sources = vec![
            NewCatalogSource::new("PHB", "Player's Handbook", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new("MM", "Monster Manual", true, "2024-01-20T12:00:00Z"),
            NewCatalogSource::new(
                "DMG",
                "Dungeon Master's Guide",
                false,
                "2024-01-20T12:00:00Z",
            ),
        ];
        insert_sources(&mut conn, &sources).expect("Failed to insert");

        assert_eq!(count_sources(&mut conn).expect("Failed to count"), 3);
        assert_eq!(
            count_enabled_sources(&mut conn).expect("Failed to count"),
            2
        );
    }
}
