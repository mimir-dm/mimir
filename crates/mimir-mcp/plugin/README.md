# Mimir DM - D&D 5e Campaign Management

Mimir is a campaign management tool for Dungeon Masters running D&D 5e games. This Claude Code plugin provides MCP tools for authoring modules, managing NPCs, and searching the 5etools catalog.

## Installation

The tools run on the Mimir server, at `/mcp` (MCP over streamable HTTP).
The plugin connects to the server; it does not run a program of its own.

### Prerequisites

1. **A running Mimir server.** On your own computer it is at
   `http://127.0.0.1:8740`; on a server, use its address (for example
   `https://mimir.example.ts.net`).
2. **The DM token**, if the server has one (`MIMIR_API_TOKEN`). A server
   with no token is in open mode and needs none.

### Environment

The plugin reads two environment variables:

```bash
export MIMIR_URL="https://mimir.example.ts.net"   # default: http://127.0.0.1:8740
export MIMIR_API_TOKEN="…"                        # the DM token; empty in open mode
```

Only the DM token works: a player link is refused.

### Claude Code Plugin Installation

Inside a Claude Code session, add the Mimir marketplace and install the plugin:

```
/plugin marketplace add mimir-dm/mimir
/plugin install mimir-dm@mimir
```

Or add the server directly:

```bash
claude mcp add --transport http mimir "$MIMIR_URL/mcp" \
  --header "Authorization: Bearer $MIMIR_API_TOKEN"
```

Mimir's Settings page (Integrations) shows this command with the server's
address.

### Claude Desktop Installation

Claude Desktop's config file starts local programs. Connect it to the server
with the `mcp-remote` bridge in `claude_desktop_config.json` (Settings →
Developer → Edit Config):

```json
{
  "mcpServers": {
    "mimir": {
      "command": "npx",
      "args": ["-y", "mcp-remote", "https://mimir.example.ts.net/mcp",
               "--header", "Authorization: Bearer YOUR_DM_TOKEN"]
    }
  }
}
```

Restart Claude Desktop after the change, then make sure the `mimir` tools show
in the tools (🔌) menu. A good first message is "Which Mimir campaign is
active?", which calls `get_active_campaign`.

Each MCP connection has its own active campaign.

Files: the tools run on the server, so they do not read or write files on
your computer. A tool that needs a file (`import_campaign`, `preview_archive`,
`create_map`, `import_adventure_pack`) takes an `upload_id`. Upload the file
first:

```bash
curl -sS -H "Authorization: Bearer $MIMIR_API_TOKEN" \
  -F "file=@campaign.mimir-campaign.tar.gz" "$MIMIR_URL/api/v1/uploads"
```

A tool that makes a file (`export_campaign`, `export_adventure_pack`,
`print_adventure_book`, `generate_map`) returns a `download_url`. Download it
with the same header: `curl -f -H "Authorization: Bearer $MIMIR_API_TOKEN"
-o <filename> "$MIMIR_URL<download_url>"`. An upload stays for one hour. A
download link works one time, for one hour.

## Available Commands

- `/mimir-campaigns` - List all available campaigns
- `/create-module <name>` - Create a new module in the active campaign
- `/search-monsters [query] [--cr <rating>]` - Search the monster catalog
- `/generate-map [preset]` - Generate a procedural Dungeondraft map

## Getting Started

1. **Check state**: Use `get_active_campaign` to see if a campaign is already active
2. **List campaigns**: Use `list_campaigns` to see available campaigns
3. **Set active campaign**: Use `set_active_campaign` with the campaign ID (or `create_campaign`, which activates the new one)
4. **Start authoring**: Create modules, add NPCs, populate encounters

## Tool Categories

### Campaign Management
- `list_campaigns` - List all available campaigns
- `get_active_campaign` - Report which campaign is currently active (never errors; call first to orient)
- `set_active_campaign` - Set the active campaign for subsequent operations
- `get_campaign_details` - Get full campaign info including modules and characters
- `get_campaign_sources` - Get enabled source books for the campaign
- `create_campaign` - Create a new campaign (name, description)
- `update_campaign` - Update campaign name or description
- `delete_campaign` - Delete a campaign and all its data
- `export_campaign` - Export campaign as a shareable archive
- `import_campaign` - Import a campaign from an archive
- `preview_archive` - Preview archive contents without importing

### Module Management
- `create_module` - Create a new module (adventure chapter)
- `list_modules` - List all modules in the active campaign
- `get_module_details` - Get module with its documents, monsters and NPCs
- `update_module` - Update module name or description
- `delete_module` - Delete a module and all its contents
- `add_monster_to_module` - Add a monster from the catalog to a module
- `add_npc_to_module` - Add an NPC to a module, by hand or from a campaign NPC (`character_id`)
- `update_module_npc` - Change a module NPC (empty text clears a field)
- `remove_npc_from_module` - Remove an NPC from a module
- `add_item_to_module` - NOT YET IMPLEMENTED (always errors); use `add_item_to_character` for loot instead

### Document Management
- `list_documents` - List documents in a module, or campaign-level documents (omit `module_id`)
- `read_document` - Read the full content of a document
- `create_document` - Create a document in a module or at the campaign level (omit `module_id`)
- `edit_document` - Edit a document using search and replace
- `delete_document` - Delete a document

### Character Management
- `list_characters` - List characters (filter by PC/NPC, location, faction)
- `get_character` - Get full character details with classes and inventory
- `create_character` - Create a new PC or NPC
- `edit_character` - Update character fields (name, role, location, ability scores, currency, race, background, etc.)
- `add_item_to_character` - Add an item to a character's inventory (with equipped/attuned flags)
- `delete_character` - Delete a character
- `level_up_character` - Level up a character (class, HP method, ASI/feat choice)
- `remove_item_from_character` - Remove an item from inventory
- `update_character_inventory` - Update quantity, equipped, or attuned status of an inventory item
- `get_character_inventory` - Get a character's full inventory

### Map Management
- `create_map` - Make a map from an uploaded UVTT file or image
- `list_maps` - List all maps in a module
- `get_map` - Get map details including token placements
- `update_map` - Update map name or notes
- `delete_map` - Delete a map
- `add_token_to_map` - Place a monster or NPC token on a map
- `list_tokens_on_map` - List all tokens placed on a map
- `remove_token` - Remove a token from a map

### Map Generation
- `generate_map` - Generate a Dungeondraft map from YAML config or biome preset
- `list_map_presets` - List available biome presets (forest, grassland, cave, desert, lake, ice_lake, arctic, swamp, forest_river, and island variants)
- `validate_map_config` - Validate a YAML map config without generating

### Catalog Search
- `search_catalog` - Search the 5etools catalog by category:
  - `category: "monster"` - Search monsters by name, CR, type
  - `category: "item"` - Search items by name, rarity, type
  - `category: "spell"` - Search spells by name, level, school
  - `category: "race"` - Search races by name
  - `category: "class"` - Search classes by name
  - `category: "background"` - Search backgrounds by name
  - `category: "feat"` - Search feats by name
  - `category: "condition"` - Search conditions by name

## Common Workflows

### Creating a New Module

```
1. set_active_campaign(campaign_id)
2. create_module(name="The Haunted Manor", module_type="adventure")
3. edit_document(document_id, search="# Module Overview", replace="...")
```

### Populating an Encounter

```
1. search_catalog(category="monster", name="goblin", cr_min=0.25, cr_max=0.25)
2. add_monster_to_module(module_id, monster_name="Goblin", count=6)
3. add_monster_to_module(module_id, monster_name="Bugbear", count=1, notes="Leader")
```

### Creating an NPC

```
1. create_character(name="Sildar Hallwinter", character_type="npc", race_name="Human")
2. edit_character(character_id, npc_role="Quest Giver", npc_location="Phandalin")
3. edit_character(character_id, strength=14, dexterity=12, constitution=13, intelligence=10, wisdom=11, charisma=8, gp=50)
4. add_item_to_character(character_id, item_name="Longsword", equipped=true)
```

### Creating a Full PC

```
1. search_catalog(category="race", name="Elf") — find exact race name/source
2. search_catalog(category="class", name="Ranger") — find exact class name
3. search_catalog(category="background", name="Outlander") — find exact background name
4. create_character(name="Thalion", character_type="pc", race_name="Elf", class_name="Ranger")
5. edit_character(character_id, strength=10, dexterity=16, constitution=14, intelligence=12, wisdom=14, charisma=8, gp=15)
6. add_item_to_character(character_id, item_name="Longbow", equipped=true)
7. add_item_to_character(character_id, item_name="Studded Leather Armor", equipped=true)
```

### Leveling Up a Character

```
1. get_character(character_id) — check current level and class
2. level_up_character(character_id, class_name="Ranger", hp_method="average")
```

### Adding Treasure to a Module

```
1. search_catalog(category="item", rarity="rare", item_type="wondrous item")
2. add_item_to_character(npc_id, item_name="Cloak of Protection")
```

### Uploading a Map

```
1. create_map(module_id, name="Goblin Cave", upload_id="<id from POST /api/v1/uploads>")
2. add_monster_to_module(module_id, monster_name="Goblin", count=2)  # returns a module_monster id
3. add_token_to_map(map_id, module_monster_id="<id from step 2>", grid_x=5, grid_y=3, label="Guard 1")
4. add_token_to_map(map_id, module_monster_id="<id from step 2>", grid_x=7, grid_y=3, label="Guard 2")
```

### Generating a Map

```
1. list_map_presets() — see available presets
2. generate_map(preset="forest", seed=42)  # returns download.download_url
```

Or with a custom YAML config:
```
1. validate_map_config(config_yaml="name: My Map\nwidth: 16\nheight: 16\n...")
2. generate_map(config_yaml="...")
```

## Source Filtering

When a campaign is active, catalog searches are automatically filtered to only include content from the campaign's enabled source books. This ensures monsters, items, and spells match the campaign's allowed content.

## Document Types

Documents can belong to a **module** or directly to the **campaign** (omit `module_id`). Campaign-level documents are useful for world lore, session notes, and campaign-wide references.

Supported document types:
- `backstory` - Background and history
- `read_aloud` - Text to read to players
- `dm_notes` - DM-only information
- `description` - Location or encounter descriptions
- `custom` - Custom documents

## Important: The User is the Dungeon Master

Never make narrative, creative, or design decisions autonomously. Always ask the user before choosing monsters, writing backstory, naming NPCs, deciding encounter composition, or making any world-building choices. Present options and let the user decide. You execute mechanically once they have chosen.

## Tips

- Always set an active campaign before using module/character tools
- Use `get_module_details` to see the full structure before editing
- Monsters and items reference the 5etools catalog - search first to find exact names
- NPCs can be assigned roles and locations for organization
- Documents support markdown formatting
