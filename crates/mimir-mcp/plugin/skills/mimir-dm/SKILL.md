---
name: mimir-dm
description: >-
  This skill should be used when the user asks to "create a D&D campaign",
  "make a new module", "add an NPC", "create an encounter", "search for monsters",
  "find D&D items", "search for spells", "list campaigns", "set up a dungeon crawl",
  "create a mystery adventure", "add loot to characters", "search for traps",
  "manage character inventory", "build an adventure", "populate a dungeon",
  "give items to players", "create a villain", "add treasure", "write session notes",
  "create campaign document", "add world lore", "campaign-level document",
  "upload a map", "place tokens", "level up character", "set ability scores",
  "set currency", "search races", "search classes", "search backgrounds",
  "search feats", "search conditions", "delete module", "delete character",
  "delete document", "create campaign", "export campaign", "import campaign",
  "homebrew item", "homebrew monster", "homebrew spell", "create custom monster",
  "create custom item", "create custom spell", "clone monster", "clone item",
  "clone spell", or mentions "Mimir campaign", "D&D 5e authoring",
  or "dungeon master tools". Provides MCP tools for campaign management, module
  creation, NPC authoring, character management, map/token placement, document
  management, homebrew content creation, and catalog searching.
---

# Mimir DM - D&D 5e Campaign Management

## Getting Started

**Orient yourself, then make sure a campaign is active before using any module, character, or document tools:**

1. **Check** the current selection with `get_active_campaign` (never errors; tells you if one is already active)
2. **List** campaigns with `list_campaigns` (or **create** one with `create_campaign`, which auto-activates it)
3. **Set** the active campaign with `set_active_campaign`

All subsequent operations require an active campaign. `create_campaign` and `import_campaign` set the new campaign active automatically.

## Files In and Out

The tools run on the Mimir server, not on the user's computer. A tool does not read or write a file path on the user's computer. Use plain HTTP to move a file, with the server address in `$MIMIR_URL` and the DM token in `$MIMIR_API_TOKEN`.

**To give a file to a tool** (`import_campaign`, `preview_archive`, `create_map`, `import_adventure_pack`):

1. Upload the file:
   ```bash
   curl -sS -H "Authorization: Bearer $MIMIR_API_TOKEN" \
     -F "file=@/path/to/file" "$MIMIR_URL/api/v1/uploads"
   ```
2. The server returns `upload_id`. Give it to the tool as `upload_id`.
3. The server keeps an upload for one hour. You can use the same `upload_id` again in that hour, for example for `preview_archive` and then `import_campaign`.

**To get a file from a tool** (`export_campaign`, `export_adventure_pack`, `print_adventure_book`, `generate_map`):

1. The tool returns `download_url` and `filename`.
2. Download the file:
   ```bash
   curl -sS -f -H "Authorization: Bearer $MIMIR_API_TOKEN" \
     -o "<filename>" "$MIMIR_URL<download_url>"
   ```
3. The link works one time, for one hour. If the download fails, call the tool again.

Ask the user where to save a downloaded file.

## Important Patterns

### Read Before Edit
Always call `get_character` / `read_document` / `get_module_details` / `get_homebrew` before making edits to confirm current state. Never edit blind.

### Catalog Exact-Match
Search tools return partial matches. When adding monsters, items, or equipment:
1. Search the catalog first (`search_catalog` with the appropriate `category`)
2. Pick the **exact** matching name from results
3. Use that exact name string in `add_monster_to_module` / `add_item_to_character`

### Clone From Catalog Before Creating Homebrew
When a user wants a custom monster, item, or spell, **always try cloning from the catalog first** rather than building from scratch. A cloned entry preserves correct 5etools JSON structure and only needs targeted edits.

1. Search the catalog for the closest match (`search_catalog` with the appropriate `category`)
2. Present options and let the user pick the base creature/item/spell
3. Clone it with `create_homebrew` (specifying `content_type`) using `cloned_from_name` and `cloned_from_source`
4. Edit the `data` JSON to apply the user's requested changes

Building homebrew JSON from scratch is error-prone — the data blobs follow 5etools format which has many nested structures. Cloning and modifying is almost always safer.

### Error Handling
- If a tool call fails, report the error to the user rather than silently continuing
- If a catalog search returns no results, try alternate names or broader search terms
- If `add_monster_to_module` fails, verify the monster name matches the catalog exactly

### Ask When Unsure
If you are uncertain about any creative decision — monster choice, encounter composition, loot selection, NPC details, homebrew modifications — **ask the user**. Present 2-3 options with brief rationale and let them choose. It is always better to ask than to guess wrong and have to undo work.

### Human-in-the-Loop for Creative Decisions

**CRITICAL**: The user is the Dungeon Master. You are their assistant, not a co-author. Never make narrative, creative, or design decisions without explicit user approval. Always present options and let the user choose. Execute mechanically once they have decided.

For the full guidelines on what requires approval vs what you can do autonomously, see references/dm-assistant-guidelines.md.

## Core Workflows

### Campaign Management

- `list_campaigns` — List all campaigns
- `get_active_campaign` — Report which campaign is active (never errors; call first to orient)
- `create_campaign` — Create a new campaign (name, description); auto-activates it
- `get_campaign_details` — View active campaign details
- `update_campaign` — Update campaign name or description
- `set_active_campaign` — Set the working campaign
- `get_campaign_sources` — View enabled source books
- `export_campaign` — Export campaign to archive file (a download)
- `import_campaign` — Import a campaign archive (an upload)
- `preview_archive` — Preview archive contents before importing (an upload)
- `delete_campaign` — Delete a campaign (irreversible)

### Create Campaign-Level Documents

Campaign-level documents are not tied to any module — use them for world lore, session notes, or campaign-wide references.

1. Set the active campaign
2. Create a document with `create_document` (title, document_type) — **omit `module_id`**
3. List campaign documents with `list_documents` — **omit `module_id`**

### Create and Populate a Module

1. Set the active campaign
2. Create the module with `create_module` (name, type, description)
3. Add narrative documents with `create_document` (module_id, backstory, read_aloud, dm_notes, description, custom)
4. Search the catalog with `search_catalog(category: "monster")` to find exact names
5. Add monsters with `add_monster_to_module` (include count and notes)
6. Search items with `search_catalog(category: "item")`; note module-level loot tracking is not yet implemented, so record intended treasure in a `dm_notes` document or hand it to an NPC/PC with `add_item_to_character`
7. Search spells with `search_catalog(category: "spell")` if the module involves spellcasting NPCs or traps

### Create and Equip an NPC

1. Create the character with `create_character` (name, character_type: "npc", race_name)
2. Set role and location with `edit_character` (npc_role, npc_location)
3. Set ability scores with `edit_character` using the named integer params `strength`, `dexterity`, `constitution`, `intelligence`, `wisdom`, `charisma` (there is no `ability_scores` array — an array is silently ignored)
4. Set currency with `edit_character` using the named integer params `cp`, `sp`, `ep`, `gp`, `pp` (no `currency` array)
5. Equip with `add_item_to_character` (item_name, equipped: true, attuned: true if applicable)
6. Verify with `get_character`
7. Put them in each module they appear in with `add_npc_to_module` (module_id, character_id, plus their role, description and secrets in that module). The module's NPCs tab lists them; `module_npc_id` places their token on a map.

### Create a Full PC

1. Search `search_catalog` with `category: "race"`, `"class"`, `"background"` to find exact names
2. Create with `create_character` (name, character_type: "pc", race_name, class_name)
3. Set ability scores and currency with `edit_character` using named params (`strength`…`charisma`, `cp`…`pp`) — ability scores cannot be set at creation
4. Set race/background with `edit_character` (race_name, race_source, background_name, background_source)
5. Add equipment with `add_item_to_character`

### Level Up a Character

1. **Read** the character with `get_character` to check current level and class
2. **Level up** with `level_up_character` (character_id, class_name, hp_method: "average"|"roll"|"manual")
3. Optionally include subclass_name, asi_type ("asi"|"feat"), asi_ability1/asi_increase1, feat_name
4. If the player chooses the feat later, do not level up again. Record the feat with `add_character_feat` (see Manage Character Feats)

### Populate an Encounter

1. Search monsters by name, CR range, or type with `search_catalog(category: "monster")`
2. Add each monster to the module with `add_monster_to_module` (specify count)
3. Search spells with `search_catalog(category: "spell")` if encounter involves spellcasters
4. Record treasure in a `dm_notes` document, or grant it to a character with `add_item_to_character` (module-level loot tracking is not yet implemented)

### Upload and Populate a Map

1. Upload the `.uvtt` file or the image (see "Files In and Out"), then create the map with `create_map` (module_id, name, upload_id; for an image, grid_px)
2. Add the monster to the module first with `add_monster_to_module` to get a `module_monster_id`
3. Place it with `add_token_to_map` (map_id, module_monster_id, grid_x, grid_y, label) — coordinates are integer grid cells and default to (0,0)
4. Place NPCs the same way with `add_token_to_map` (map_id, module_npc_id, grid_x, grid_y, label)
5. Review with `get_map` to see all token placements
6. Remove misplaced tokens with `remove_token`

### Manage Character Inventory

- `get_character_inventory` — view full inventory
- `add_item_to_character` — add items (set equipped, attuned flags)
- `update_character_inventory` — change quantity, equipped, or attuned status
- `remove_item_from_character` — remove items by inventory ID

### Manage Character Spells

- `list_character_spells` — list all known spells, optionally filtered by class or prepared status
- `add_character_spell` — add a catalog or homebrew spell to a character's known spells (set `prepared: true` to add it already prepared)
- `remove_character_spell` — remove a spell by name, optionally scoped to a specific class

Set a spell's prepared state with the `prepared` flag when calling `add_character_spell`. Use `spell_source: "HB"` when adding homebrew spells, and verify the homebrew spell exists in the campaign with `list_homebrew(content_type: "spell")` before adding it to a character.

### Manage Character Feats

- `list_character_feats` — list the feats of a character, with the source book and how the character got each feat
- `add_character_feat` — record a feat outside level-up, for example an ASI choice that the player made later
- `remove_character_feat` — remove a feat by name

The feat must be in the catalog. Find its exact name and source with `search_catalog(category: "feat")`. The default source is PHB and the default `source_type` is `asi`. A character can have a feat only one time, unless the catalog marks the feat as repeatable.

### Review Module Structure

Use `get_module_details` to see the full structure before editing — it returns the module's documents and monsters in one call. (Module-level item/loot tracking is not implemented, so no items are returned.)

### Create Homebrew Content

Homebrew content lets the DM create custom items, monsters, and spells that don't exist in the catalog. The recommended workflow is **clone and edit**, not build from scratch.

#### Homebrew Items
1. Search the catalog with `search_catalog(category: "item")` to find a similar base item
2. Clone with `create_homebrew(content_type: "item", name, data, item_type, rarity, cloned_from_name, cloned_from_source)`
3. Review with `get_homebrew(content_type: "item", id)`
4. Edit with `update_homebrew(content_type: "item", id)` to refine the data JSON
5. List all with `list_homebrew(content_type: "item")`

#### Homebrew Monsters
1. Search the catalog with `search_catalog(category: "monster")` to find a similar base creature
2. Clone with `create_homebrew(content_type: "monster", name, data, cr, creature_type, size, cloned_from_name, cloned_from_source)`
3. Review with `get_homebrew(content_type: "monster", id)`
4. Edit with `update_homebrew(content_type: "monster", id)` to adjust the stat block JSON
5. List all with `list_homebrew(content_type: "monster")`

#### Homebrew Spells
1. Search the catalog with `search_catalog(category: "spell")` to find a similar base spell
2. Clone with `create_homebrew(content_type: "spell", name, data, level, school, cloned_from_name, cloned_from_source)`
3. Review with `get_homebrew(content_type: "spell", id)`
4. Edit with `update_homebrew(content_type: "spell", id)` to adjust the spell data JSON
5. List all with `list_homebrew(content_type: "spell")`
6. Add to a character with `add_character_spell` (spell_source: "HB", source_class: the granting class)

**Important**: The `data` field is a JSON string following 5etools format. Always clone from catalog to get the correct structure, then make targeted edits. If you must build from scratch, validate the JSON is well-formed before saving.

## Document Types

Documents can belong to a **module** (provide `module_id`) or the **campaign** (omit `module_id`).

Supported types for `create_document`:

- `backstory` — Background and history
- `read_aloud` — Text to read to players
- `dm_notes` — DM-only information
- `description` — Location or encounter descriptions
- `custom` — Custom documents

## Source Filtering

When a campaign is active, catalog searches are automatically filtered to only include content from the campaign's enabled source books. This ensures monsters, items, and spells match the campaign's allowed content.

## Additional Tips

- Assign NPCs roles and locations for organization
- Documents support markdown formatting for rich content
- Use `list_characters` with location or faction filters to find NPCs by area
- For exact parameter names (ability scores, currency, etc.), see references/tool-parameter-reference.md
- When deleting homebrew content, check if any modules or characters reference it first
- Homebrew monsters appear with source "HB" in module monster lists
- Homebrew spells added to characters appear with source "HB" on the character sheet and in spell card PDF exports
