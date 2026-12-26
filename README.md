# Phanes Speedrun

Build editable 3D worlds from short instructions. A local Rust engine generates the geometry and a Three.js editor renders it in the browser. The project runs offline after setup.

## Start with a landscape

In an empty project, enter `explore a lake between two cities` or choose **Build → Lake studies**. Compare two ranked plans and a wildcard. **Prefer** teaches a five-weight model which layouts you like. **Build** places a map without changing your preferences. Try `a lake between a village and a forest` to change the surroundings.

To compare tower designs, open **Build → Tower studies** or enter `explore towers`. The editor renders three options with predicted part counts. Choose **Floor plan** to see room functions, stair routes and the ground-floor exit. A sampled stair check flags missing support, excessive rises and blocked headroom between occupied floors. **Reroll rooms** keeps the exterior fixed. **Prefer these rooms** teaches the project to favor the new furnishing over the previous one. Preferences for architecture and landscapes are stored separately.

Open **Build → Façade pieces** or type `facades`. Choose a finish, a 4–7 m bay width and up to 32 repeats. Click a thumbnail to place a strip at ground level facing the camera. Thumbnails use fixed 4.8 m dimensions, with one cached sheet per finish.

Type `windows` for 18 additional styles, including round arches, bay windows, café awnings, industrial grids and clerestories. Append `window=arch` or `window=wildcard` to a scheme command for eligible bays.

For a complete exterior try `scheme apartment home 5 5 spiral brick balconies=0.8`. The balcony value is a seeded probability per eligible stack. Use 0 to turn them off or 1 for every eligible upper residential bay. Other finishes are limestone and graphite. Existing saved models retain their geometry.

Enter `scheme apartment home 3 5 spiral` to build a three-level apartment wing. Type `section home 1 0` for a cutaway of the first apartment above the lobby. Use `section home 1 2` for its neighbor and `section off` to restore the camera. A pair shares a single hallway entrance. An odd bay becomes a utility room.

Enter `scheme mixed wing 4 5` to create four floors of five bays with a shared rear corridor, stair enclosure and elevator. Append `spiral` to the scheme command for a helical stair with a handrail. Enter `lift wing 2` to call the car to level 2. Replace mixed with hotel, apartment, office or retail. These are layout studies for 3D scenes.

Open **Build → Walk routes** after placing a fitted loft, or enter `walk demo-0-0` for a loft named `demo`. Choose a floor, select a living room style and density, then click **Arrange rooms**. Undo restores the previous layout. You can play either room’s route to the stairs. The floor list flags rooms disconnected from the entrance. On the ground floor the animation continues along the orange exit path when available. Move a prop and reopen the inspector to compare distances. This sampled check uses a local 10 cm grid and approximates tilted props with bounding boxes.

Press **5** and choose **Procedural architecture → Loft · spiral core** to add twisting towers. Use the [virtual MCP guide](AGENT-EDITING.md) to estimate geometry costs and send revision-checked edits. Saved recipes, the `speedrun-maker` executable, the `webjs-maker` connection and the [GitHub URL](https://github.com/Wolvend/WebJS-Speedrun) remain compatible.

## Build your own models

Open **Build → Model builder**. Start from a blank design or the cargo handler. Drag the preview to orbit. Choose a part, then change size, rotation, offset and paint. Use **+ Part** to attach a child at the selected part's top. A socket is the point on the parent. A pivot is the point on the child. Coordinates run from −1 to +1 in half extents, so [0,1,0] means the middle of the top face. Offsets are in meters in the parent frame. XYZ rotations are in degrees. **Keep level** follows the socket position while keeping the part oriented in model space. **Span to** fits the local Y axis between two sockets for struts and hydraulic rods.

Choose **Create and place** to store the family. Select an instance and use **Edit parts** to override its paint, dimensions, rotation or position, or switch to the entire family. Restore inherited values per part. Family edits preserve overrides. Changing the detail slider previews levels 0–4 and sets the level for new placements or the selected instance. Family-wide detail visibility comes from each part's minimum level. A family update changes all linked copies atomically. Use **Place another** or the existing pattern tool to add instances.

### Compact virtual MCP calls

Ask `maker_inspect` for `{"help":"model"}`, `{"help":"world"}` or `{"help":"edit"}` only when needed. Use `{"model":"*"}` for available project models, `{"model":"loader","part":"*"}` for part IDs, or supply one part name. Get the current revision before editing. Below is a complete first request to `maker_edit` on an empty project.

```json
{"base_revision":0,"ops":[
 {"op":"define_model","id":"loader","definition":{"version":1,"nodes":[
  {"id":"base","shape":"box","size":[2,2,2],"color":"#665544"},
  {"id":"arm","parent":"base","shape":"box","socket":[0,1,0],"pivot":[-1,0,0],"size":[2,0.3,0.3],"color":"#ffaa22"},
  {"id":"tip","parent":"arm","shape":"sphere","socket":[1,0,0],"size":[0.4,0.4,0.4],"color":"#445566","detail":2}
 ]}},
 {"op":"pattern","object":{"id":"m","prefab":"loader","position":[0,1,0]},"count":[10,10],"spacing":[5,5]}
]}
```

Rotate every arm, recolor one tip and fork a longer machine without resending geometry.

```json
{"base_revision":1,"ops":[
 {"op":"edit_part","model":"loader","part":"arm","patch":{"rotation":[0,0,30]}},
 {"op":"edit_part","model":"loader","part":"tip","instance":"m-0-0","patch":{"color":"#33aacc"}},
 {"op":"derive_model","id":"reach","source":"loader","patches":{"arm":{"size":[4,0.3,0.3]}}}
]}
```

Set `reset:true` on an instance edit to remove that part's overrides. Use `{"op":"model_level","id":"m-0-0","level":1}` to hide the level-2 tip. A node can have `limits` as two XYZ rotation triples. A span node uses `to` and `end` for its target ID and socket. It derives its length and rotation, so leave pivot and rotation zero. Nodes must reference earlier nodes. At most 128 definitions per project, 128 nodes per definition, and existing scene and file limits apply. Redefining an ID replaces the family. Fork to a new ID to preserve it. Built-in solid prefabs of up to 128 supported parts can be forked using IDs p0, p1, etc. Patterns work for project models. Saved assemblies and the static catalog GLB exporter do not embed custom project definitions.

For the implementation roadmap see [SPEEDRUN-BUILDER.md](SPEEDRUN-BUILDER.md). It includes proposed features beyond this release. For short sessions use [BUILDER-QUICK.md](BUILDER-QUICK.md).

## Generate a region

Open **Build → World generator**. Preview a seed before adding the region. Wildcard cycles through forest, woodland edge, village, city and megacity using the seed modulo five. Change the color seed independently to compare paint schemes with fixed geometry. The 167 base models include geology, working harbor, civic, street, transport and vegetation assets. Variations reuse cached geometry recipes.

For virtual MCP world recipes, try `{"id":"edge","layout":"fringe","origin":[0,0,0],"cells":8,"spacing":15,"seed":41,"color_seed":68,"road_style":"main_road","curvature":0.52,"detailed":true}`. Street plans for fringe, city and megacity support auto, main_road, high_street, boulevard and highway. Curvature ranges from 0 to 1. Rust saves lane counts, interrupted marking intervals and crossing positions. The editor paints these onto the terrain. The bypass has no ramps or traffic simulation.

### Terrain and districts

- Choose `mountain` with a `profile` of alpine, ridge, canyon, mesa, gorge, glacial, spires or caldera. Relief is in meters. Steepness, roughness and rockiness are independent 0–1 controls. Azimuth is in degrees. The 65×65 terrain uses drainage and sediment redistribution. Turn off extra details for a 33×33 output. A height field cannot represent overhangs, so the generator seats fractured rock models into steep faces and follows downhill paths for debris.
- Choose `river`, `coast` or `port` for a 33×33 shoreline. River width is measured in meters with a three-cell minimum. Port regions need 54–400 m across. Quay freeboard is 1.12 m, pier decks sit 0.64 m above the water, and the water surface is level. These are static scenes.
- Biomes for mountains and shores include auto, temperate, alpine, desert, snow and volcanic. The snow line is a fraction of the local elevation range. Biomes share base meshes.
- City parking options are auto, none and retail. Parking requires 13 m spacing and up to 12 cells per side. Roundabout chance defaults to zero and admits at most one eligible two-lane junction. Greenery controls planted areas independently of density.
- A single generated region gets a render-only reflected horizon. These surroundings may repeat and are excluded from the editable scene and exported models. When editing multiple regions, only their actual terrain is rendered.

Example virtual `maker_edit` operation

```json
{"op":"generate","id":"gorge","origin":[0,0,0],"layout":"mountain","profile":"gorge","biome":"desert","seed":43,"spacing":15,"cells":8,"relief":55,"steepness":0.86,"roughness":0.58,"rockiness":0.65,"detailed":true}
```

Run `node tools/generator-smoke.cjs http://127.0.0.1:PORT` against an empty editor with Chrome and Playwright installed. Set COMMIT=1 only on a disposable project to also exercise applying the preview.

## Open the editor

Build with stable Rust and Cargo.

```powershell
cargo build --release --locked
.\target\release\speedrun-maker.exe --project projects\floodgate.json --port 8741
```

Open the printed loopback URL. A new project starts with the canal layout. Add `--empty` when creating a blank project. Choose a prefab, click to place it, and adjust the result in Properties. [Model catalog](MODEL-CATALOG.md) lists the original placeable types.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Command field |
| F | Frame selection |
| Ctrl+D | Duplicate selection |
| Delete | Remove selection |
| Ctrl+Z / Ctrl+Shift+Z | Undo / redo |
| Arrow keys | Nudge selected object on the ground plane |
| [ / ] | Rotate selected object by 15 degrees |
| Esc | Cancel placement |

Example shortcuts: `place air conditioner`, `add condenser 2 1 4`, `grid bollard 4 3 2 3`, `district`, `snap condenser-1 homes-west right`. The command field also accepts a JSON array of typed operations. Guide export produces synchronized RGB and linear depth PNGs with a camera manifest.

## Trusted local HTTP and CLI

- `GET /api/health` identifies the local engine.
- `GET /api/catalog` returns 104 IDs, categories, primitive counts and bounds.
- `GET /api/scene` returns the objects, instanced geometry and current revision.
- `POST /api/edit` takes `{ "base_revision": 0, "ops": [...] }`. A bad operation rolls back the full batch. A stale revision receives HTTP 409. The response includes changed objects and geometry chunks.
- `POST /api/undo` and `POST /api/redo` take `{ "base_revision": 1 }`.
- `GET /api/project` retrieves the native project representation.

Local mutations use `Content-Type: application/json` and `X-Speedrun-Maker: 1`. See the examples in [agent editing](AGENT-EDITING.md) or use `node tools/maker-client.cjs`. The editor exposes `window.speedrunMaker` for inspecting state, applying operations and capturing the active camera.

## Virtual Maker MCP

Run the native executable as a stdio server with an explicit Maker project file:

```powershell
codex mcp add webjs-maker -- C:/path/to/speedrun-maker.exe --mcp --project C:/path/to/projects/virtual.json
```

The stdio tools operate only on the project chosen by this trusted launch command. They expose catalog search, scene inspection, atomic edits, undo/redo and the bound preview address. Tool arguments cannot select another file or URL, execute shell commands, call arbitrary HTTP endpoints or access provider credentials. The Rust process owns the scene and its matching loopback viewport. [Trust boundary and verification](SECURITY.md).

### Fast visual iteration

The Rust CPU renderer returns a JPEG alongside the usual MCP text. It uses oriented boxes for layout and placement. Check curved surfaces, lighting and materials in WebGL. The preview needs no browser, GPU or provider call. Model-side image processing may still incur charges.

| Tool | Arguments | Result |
| --- | --- | --- |
| maker_catalog | `{"query":"air conditioner","sheet":true}` | Up to five 112x112 independently framed models in match order. Check size_m for scale. |
| maker_preview | `{"view":"iso"}` | Auto-framed 320x208 scene with up to six visible IDs by pixel area |
| maker_preview | `{"view":"front","id":"homes-west","revision":3}` | Isolated object from world -Z. A stale revision fails. |
| maker_preview | `{"view":"top","since":3}` | Skip the image at revision 3. Reuse since only for the same scene, view and object. |
| maker_edit | `{"base_revision":3,"ops":[{"op":"set","id":"ferry","yaw":15}],"view":"iso"}` | Commit and see the scene in one call. A preview_error after success means the edit already committed. |

Set `"lighting":true` alongside view in maker_preview or maker_edit for optional screen-space contact shading and warm highlights. Lighting defaults off. Omit since when changing lighting, camera or object.

Search uses local word associations. Try HVAC, seating, tropical, hospital, underwater or skyline. Omit sheet and view for text-only replies.

### Groups and procedural assemblies

Shift-click objects in the viewport or scene list. Select all acts on the full object filter. Press 2 for Move and drag X, Y or Z, or drag Rotate or Scale horizontally. Shift gives finer adjustment. Escape cancels a drag. Transforms use the mean of the object origins. Rotation is around Y and scale is uniform.

Open Assemblies in the library to save up to 64 selected objects. The first is the anchor. Select a saved assembly or a built-in district kit, click the ground, set grid counts and spacing, then apply the preview. Each stamp creates independent objects. Undo reverts the whole batch.

## Agent guidance

Use the [agent mission prompt](AGENT-MISSION.md) when assigning scene or engine work. The [50-item roadmap](SPEEDRUN-50.md) covers iteration, visual quality, token use, engine performance, and screenshot grounding.

## Verify

```powershell
cargo test --locked
node tools/mcp-smoke.cjs --benchmark
.\target\release\speedrun-maker.exe --benchmark
```

The native benchmark builds a deterministic scene of at least 100,000 primitives. It measures Rust geometry compilation. Viewport frame rate depends on the browser, GPU, resolution, and view. Project files persist the latest committed scene. Undo and redo history is session-local. Character models are blocking proxies. The bundled Three.js build is provided under its [MIT license](web/vendor/three-LICENSE.txt).

### Camera guides for animation and video

Run Maker, install Playwright in your development environment and use local Chrome.
With the port printed by Maker and a fresh output directory, run

```sh
node tools/guide-sequence.cjs http://127.0.0.1:PORT tools/canal-shot.json artifacts/take01
```

Copy the sample shot for any project. Eye and target are XYZ coordinates in meters.
The camera eases between both poses. Frames are numbered from zero. Each color PNG
has a matching inverse linear depth PNG (white at zero, black at the fixed far
distance). The camera.json file records every pose, frame rate, and revision.
Keep the project unchanged until capture finishes. A missing camera.json means
the take is incomplete. Feed the original frames to downstream tools when possible.
For a playback copy of the 24 fps sample, run

```sh
ffmpeg -framerate 24 -i artifacts/take01/color-%05d.png -c:v libx264 -crf 16 -pix_fmt yuv420p take01.mp4
```

Quality can be eco, auto or high. Eco skips weathering, shading bevels, shadows
and reflections. Apartment stacks use 12 cached layouts selected by object ID.
Existing projects retain their transforms but apartment silhouettes and bounds
change, so check clearance around balconies and rooftop structures.

## Benchmark Lab and procedural worlds

Open **View → Benchmark Lab** to compare three strategies at a fixed resolution. The lab holds 1,000,000 deterministic lot records (two bytes each, coordinates implicit), separate from the editable project. The full scan tests every lot for distance. The indexed pass visits an 87 × 87 window with identical geometry. Adaptive also simplifies distant buildings. Each mode uses distance and frustum rejection. The lab checks visible counts and ID hashes for each pose. These are synchronized measurements with a one-pixel GPU readback, not FPS guarantees. Lab memory also includes geometry, the browser and GPU.

Use Chrome and Playwright for the browser comparison. Set SPEEDRUN_HARDWARE=1 for hardware or omit it for SwiftShader. Pass an optional previous report as the final argument to check median and p95 budgets on matching scenes. Run on idle hardware. The compiler comparison uses two prebuilt release executables and reports process peak working sets on Windows.

```powershell
node tools/lab.cjs http://127.0.0.1:PORT artifacts/check artifacts/baseline.json
./tools/compare.ps1 path/to/old.exe path/to/new.exe
node tools/export-pack.cjs target/release/speedrun-maker.exe artifacts/new-pack
```

The exported model pack contains GLBs with editable JSON part recipes. It captures static catalog models, not viewport shaders, per-scene height fields, camera controls or the procedural generators themselves.

### Generate editable regions

In an empty editor, enter `generate village 42 8 5` (layout, seed, cells per side, relief in meters). In the virtual MCP use maker_edit with dry_run, view and the current base_revision. Set dry_run to false after inspecting the preview.

```json
{"base_revision":0,"dry_run":true,"view":"iso","ops":[{"op":"generate","layout":"forest","origin":[0,0,0],"id":"grove","seed":42,"cells":10,"density":0.85,"spacing":6,"relief":4,"heightmap":[0,2,4,1],"palette":["small-tree","shrub","palm"]}]}
```

Layouts are village, city, megacity, forest and scatter. A palette can contain up to 32 built-in IDs, including repeated IDs to weight choices. Each region uses a unique prefix and produces individually editable objects and a 33 × 33 vertex terrain. Supply a flat row-major square elevation array from 2 × 2 to 65 × 65 in meters. The generator resamples it, adds procedural relief, then levels small urban sites on layouts up to 16 cells across. CPU previews approximate the surface. Villages spanning 56–256 meters with up to 16 cells per side use Rust-generated roads and frontage placement. Other sizes retain the compact grid generator. Existing projects retain their saved layout. Placement checks spacing within the generated region, not existing objects. Use non-overlapping origins. The normal scene budget still applies, so start with 6–10 cells and dry-run larger requests.

See [100 development ideas](WORLD-ROADMAP.md).

### Village roads

The Rust generator traces a main route, steering toward low grades and gentle turns. Side roads begin on the main route. Candidate buildings face their frontage and pass footprint and road clearance tests before insertion. Open lots can receive stone walls, a well and clustered planting. The browser projects entrances onto the saved routes and composites paths and shoulders before the unmarked road surfaces. The underlying terrain remains editable as a height field. This is a local heuristic and does not guarantee maximum road grade or accessibility.

References for the independently implemented approach include [Martin Evans on road constraints](https://martindevans.me/game-development/2015/12/11/Procedural-Generation-For-Dummies-Roads/), [MapGenerator streamline integration](https://github.com/ProbableTrain/MapGenerator/blob/master/src/ts/impl/streamlines.ts) and [Red Blob Games on multiscale noise](https://www.redblobgames.com/maps/terrain-from-noise/).

[Timeline, virtual MCP and Cut evidence](timeline/README.md)

### Local model library

Open Build → Model builder → Local model library. Give a family a name and space-separated tags, then save it. Search by name or tag prefixes, select a version and load it as an editable draft. Create and place writes an independent copy to the project. Library saves are separate from project undo. Only family definitions are stored, without placement or per-instance overrides. Saving identical content with the same name updates tags. A different definition under that name gets a separate key.

The editor uses %LOCALAPPDATA%/WebJS-Speedrun/models.sqlite3 on Windows. Use --asset-db PATH to choose another file at startup. The bundled SQLite engine uses a prefix index, a 2 MiB page cache target and a single payload per unique definition. Import checks its full SHA-256 digest and model limits. Built-ins and project assemblies remain available without this file. Close the editor before copying the database for backup.

Virtual MCP has no library by default. Add --asset-db PATH to the host launch arguments to opt in to a particular catalog. Every saved name, tag and family in that catalog is then available for discovery and import. Use a separate file for unrelated trust domains. MCP cannot write to the library or choose a database. The local editor can save explicitly. Import into an unused family ID and place in the same atomic maker_edit call. Use the revision from maker_catalog and replace KEY with the returned 24-character key.

    maker_catalog {"saved":true,"query":"port hand","limit":3}
    maker_edit {"base_revision":0,"ops":[{"op":"import_model","key":"KEY","id":"loader"},{"op":"add","object":{"id":"loader-1","prefab":"loader","position":[0,0,0]}}]}

Run node tools/assets-smoke.cjs with SPEEDRUN_MAKER_BIN pointing to the build. For UI verification run node tools/assets-ui.cjs URL against a disposable --empty project with a separate disposable --asset-db.

### Procedural catalog

Build → Model builder → Local model library → Procedural shows twelve entries at a time. Use the arrows or search by tag, name or paint group. Load a draft to see its geometry, adjust its part settings and place it. The builder loads full recipes, with its Detail slider controlling preview and instance visibility.

The 24 Rust generators each produce four variations. A counting pass during compilation records part budgets and group names. On first stock search an in-process SQLite temporary index receives only this metadata. The existing model library file is unchanged. No thumbnail or mesh is constructed by search. With the database enabled, virtual MCP can query as follows.

    maker_catalog {"stock":true,"query":"shop","limit":3}
    maker_catalog {"stock":true,"query":"arch-corner-store-1","limit":1,"info":true}

Compact results are [key, minimum parts, full parts]. Use offset to page when more is true. With info enabled, cost lists the cumulative part counts for levels 0 through 4 and groups lists the available paint targets. These counts measure primitives, not triangles or GPU time. Use the actual returned revision for edits.

    maker_edit {"base_revision":0,"ops":[{"op":"import_model","id":"shop","key":"stock:arch-corner-store-1","detail":2,"scale":1.1,"paint":{"wall":"#96725a"}},{"op":"add","object":{"id":"shop-01","prefab":"shop","position":[0,0,0]}}]}

A stock import generates only the requested family. Detail caps the parts kept in that definition. Omit it to keep all levels for later instance changes. Paint groups can include higher-detail parts that only appear at those levels. Scale is uniform, from 0.05 to 20. Imported nodes have stable group and ordinal IDs. Reuse one definition with pattern and edit individual nodes with edit_part. Once placed, a project needs no external library.

### Modular buildings and interiors

Click Blocks (5). With nothing selected, pick a preset or type floors from bottom to top. Each character is a 4 × 4 m bay. The standard floor height is 3.2 m. Click the ground to position the first bay. Preview and apply as one undo step.

    {"op":"build","id":"arcade","plan":"SES/WBW/GWG/RTR","position":[0,0,0],"yaw":180,"seed":7}
    {"op":"build","target":"arcade-0-2","piece":"bay-store","id":"wing","face":"right","count":3}
    {"op":"furnish","id":"arcade-1-1","room":"living","seed":12}

Use the operations above in maker_edit or ask maker_inspect for help=build. Plan characters are E entry, S store, W window, B balcony, G glass, L louver, T terrace and R roof. Only the last floor accepts T and R. Floor and column indices start at zero. Plans are rectangular and one bay deep. A repeated row uses suffixes -0, -1 and so on. One piece uses the exact ID.

Select an object and press 5 to extend along any local face. The new piece inherits scale, sides align at the base, and the turn field counts quarter turns relative to the anchor. Omit piece to copy the selection. Snapping uses rotated local bounds. The editor rejects occupied bay origins, but does not perform arbitrary mesh collision tests. Connections place independent objects. Select them together to move a group.

Auto picks a room from the bay type. Choose living, bedroom, office, lobby, utility, shop or exterior to override it. The seed and object ID determine the layout variant. Room furnishings are shared prefab parts and side openings align between bays. They are visual sets with open window frames, no simulated navigation or functional doors. Refit selected room changes a single bay. View inside moves the editor camera into it.

### Stair cores and room detail

Enable Connect floors with stairs in Blocks, or pass "stairs":true in a build plan. This reserves one additional 4 m column to the right. Two flights of nine risers connect each pair of occupied floors. The upper landing stops at the last occupied floor, below a final roof row. Use consistent roof rows. A stair core requires at least two fitted levels. The switch is off by default for existing MCP requests.

Auto and Eco hide the furniture batch of distant chunks at nominal 70 m and 32 m thresholds scaled by object size, with hysteresis. Walls and stairs remain. High keeps the furnishings. This saves submitted instances, not project storage or initial geometry generation. Timeline playback keeps room details visible. Use exterior-only buildings to omit interior generation entirely.

### Ushbar Workbench

The optional --ushbar flag adds POST /mcp at the editor's bound loopback address. Supply an explicit --project and a dedicated random USHBAR_MCP_SPEEDRUN value (32–128 base64url characters) through the launch environment. Configure the Workbench client with that environment-variable name and set USHBAR_MCP_SPEEDRUN_ENDPOINT to the exact local /mcp URL. Never put token values into a prompt or command line. Review operations in the host. Use --asset-db to opt into a model library. Stdio remains available with --mcp.

For an isolated integration run, set USHBAR_SOURCE to a trusted Ushbar source checkout containing workbench_mcp_connections.py and SPEEDRUN_MAKER_BIN to the compiled Maker executable. Use Python with pywin32 on Windows. Run python tools/ushbar-smoke.py. Add --demo projects/arcade.json to retain a new scene after the smoke test. The test creates a temporary connection, previews, commits, refits and undoes the refit. No live desktop settings are changed.

### Corridor layout and second frontage

Run `scheme apartment home 5 5 sides=2 hall=1 window=wildcard` in the editor.
For virtual MCP, preview with maker_inspect under `scheme` and submit the same fields
with maker_edit in an ops array.

```json
{"op":"scheme","kind":"apartment","id":"home","floors":5,"bays":5,"sides":2,"hall_density":1,"window":"wildcard","seed":42}
```

Omit sides for automatic layout. Hotels and apartments at least six bays wide
use two banks (hotels at any width). Force 1 for a glazed corridor or 2 for
outward-facing rooms across a shared hall. Rear IDs follow `home-rear-floor-column`.
Inspect rear_floors_bottom_up and suite side before addressing a bay.
A second bank uses more floor area and instances. Check site depth before building.
Hall density is stepped. Zero keeps the basic runner and ceiling lights. Positive
values add plates and end signs, 0.23 adds lobby mailboxes and seeded furniture or
fire equipment, 0.55 adds plants, 0.8 adds sconces in middle bays. The default
is 0.55. Decorations occupy one edge to preserve the main walking lane.
These are schematic models without building-code certification.

### Angled wings

* `scheme apartment crescent 4 8 sides=2 bend=12 hall=1 window=wildcard` turns 12 degrees at each of seven seams.
* `scheme hotel elbow 4 6 bend=-30 corner=3` turns once after bay three.
* Virtual MCP accepts numeric `bend` and optional `corner` on scheme for both inspect and edit. Zero keeps the straight layout. Use up to 15 degrees per seam and 150 total, or 35 degrees at a single corner.

Rooms widen to preserve furniture clearance. The included angle is split across each joint using tapered floor and ceiling panels. The curve is faceted. Bent buildings use plain ceiling slabs for the roof and omit the straight decorative crown. Estimated room areas use mid-depth widths. Large double-sided wings can reach the project model limit earlier than straight wings.

### Triangular building pieces

Use `corner glass 6 3 0.25 45` in the editor. Arguments are type, base width in metres, depth, tip fraction and yaw in degrees. Choose triangle, glass, wall, balcony or roof. The base centre sits at the viewport target on the ground. Move or snap the instance to your building. The base stays open so a room can connect.

For virtual MCP use maker_inspect with facade_kit, then maker_edit with the same fields and op facade_kit. The types are triangle, corner_glass, corner_wall, corner_balcony and corner_roof. Each returns three local XZ anchors and the footprint area in preview. Width spans 1–16 m and depth 0.5–12 m. Tip 0 and 1 make opposite right triangles. Tip 0.5 centres the point. Repeat with count to share one model definition.

```json
{"op":"facade_kit","piece":"corner_glass","id":"point","width":6,"depth":3,"tip":0.25,"yaw":45,"position":[0,3.2,0]}
```

### Rounded corners and apartment dressing

Use `roundcorner glass 3 90 0` for type, radius in metres, sweep and yaw in degrees. Types include slab, glass, wall, balcony and roof. Each sector opens along its two radii and faces local +Z. The pivot is the centre of the circle. The generator uses 3–12 flat segments. Inspect returns the actual polygon area and both endpoints plus the pivot.

Virtual MCP example
```json
{"op":"facade_kit","id":"veranda","piece":"round_balcony","radius":3,"sweep":90}
```

Try `scheme apartment flats 4 5 props=1 hall=0.4`. Set `prop_density` in scheme preview or edit from 0 to 1 (default 0.55). It controls extra tabletop, kitchen and bedside items in paired suites. Zero leaves the original furnishings. Higher values add detail in steps. A seeded table setting uses up to nine parts. Repeated floors share models.

### Apartment details

In paired suites, `scheme apartment home 3 5 balconies=0 props=1` enables the full interior detail test. Use `section home 1 0` to inspect the first pair upstairs. Compare with `props=0` in a fresh project. The numeric virtual MCP field is `prop_density`.

* From 0.25, the galley gets an oven and extractor, and the private bay gets a shoe rack and shower hardware.
* From 0.5, the entry gets a mirror and key hooks. A soundbar, router and remote accompany the TV.
* From 0.55 through 0.8 the generator adds bathroom accessories, toaster, hanging garments, storage bins, laundry and books. Curtains are limited to straight bays.
* The 128-part limit applies per module. Crowded modules retry at lower detail thresholds before dropping any required geometry. The inspect value reports requested density. Reused floors can repeat the same accessory arrangement.

### Learn prop density locally

When a user prefers one density over another, record `preferprops 0.75 0.3 24` for a winner of 0.75, a loser of 0.3 and a 24 m² room. Virtual MCP accepts `{"op":"prefer_props","winner":0.75,"loser":0.3,"area":24}`. Only record explicit choices. Use `resetprops` or `reset_prop_taste` to clear the project preference.

The local pairwise ranker scores five density levels using clear room area. It starts at 0.55. Inspect scheme fields front_props and rear_props before building. An explicit props value takes priority. This affects future generation only. Apartment, office, retail, mixed and hotel schemes share the preference. Their procedural placement rules select the supported surfaces and objects. The ranker learns density only. It does not learn geometry, layouts or object identities.

### Fast modeling

Try `forge shrine ancient shrine` or `forge fence row 8 posts at 0 1 0 size .1 2 .1 step 1 0 0 iron`. Use the same text through virtual MCP. See [worker commands](AGENT-EDITING.md#build-a-model-from-short-phrases).

### Architecture catalog

Open Build → Architecture or type `models`. Select a style, click pieces in order, then use / between floors. Try `kit arcade gothic shop arch door / window balcony window / 3 roofs`. Style names can change anywhere in a row. The first module sits at the view target. The grid advances 4 m along local X and 3.2 m per floor. Faces look along +Z. These are open construction pieces. Plan the side and back walls separately. Seed changes window divisions. Repeated pieces in one plan share editable geometry.

| Styles | Pieces |
| --- | --- |
| ancient, medieval, gothic, timber, renaissance, victorian | door, window, wall, arch, balcony, shop, corner, arcade, screen |
| deco, industrial, brutalist, modern, scifi, horror | floor, roof, stairs, rail, column, bench, lamp, planter, awning |

Any style works with any piece. Structural and furniture models share geometry across multiple styles. The 432 combinations include palette variants.

### Standalone props

Open Architecture with `models`. Choose Street and market or Furniture and equipment. Previews on those pages fit each object individually. The number on each tile is its primitive count.

| Page | Pieces |
| --- | --- |
| Street and market | stall, crate, barrel, fountain, well, bollard, sign, bin, barricade |
| Furniture and equipment | desk, chair, shelf, locker, counter, terminal, tank, generator, cot |

Try `kit square medieval stall 2 crates barrel modern lamp`. Repeats within one kit share definitions. The 4 m grid is for initial placement. Move individual objects for a tighter arrangement. Benches, lamps, planters and bollards vary structurally by style group. Tank shape can change with the seed. Other props reuse geometry across palettes.

Virtual MCP workers can query `maker_catalog` with `{"architecture":true,"query":"stall","max_parts":32}`. Check the chosen seed through maker_inspect kit before applying the plan.

### Terrain-following light rail

On a generated, unrotated 160–1000 m patch, enter `transit valley-ground line 0.85` in the editor command bar. Replace valley-ground with the terrain object ID. The command opens the timeline. Use Play to ride out and back. For virtual MCP, preview with maker_inspect and the following arguments.

```json
{"transit":{"id":"line","terrain":"valley-ground","density":0.85}}
```

Use maker_edit with `{"op":"transit","id":"line","terrain":"valley-ground","density":0.85}` in ops. The generated line uses 51 or 52 model slots. Undo before trying a different route. This is a baked shuttle. Regenerate after editing the terrain.

The solver tests four orientations with smooth offsets and bends, scores height and support cost, and uses nearby object footprints and height as a rough destination proxy. Density (0–1, default 0.5) weights that proxy. At 0.65 or above on patches at least 450 m wide, it requests a middle station. It can reject cluttered sites. To reserve a corridor, generate terrain before adding dense scenery. The 3.5% grade cap, 14 m/s speed cap and eight-second stops are simulation settings. This version has no pedestrian access solver, signaling, road crossings, tunnels or train dispatch. Check clearances visually, especially small props and steep slopes.

### Two towns, one terrain model

In an empty scene use `basin line 42 0.85` for a glacial lake or `coast line 42 0.85` for the sea. Open Play to follow the shuttle timeline. These recipes are centred at the origin and do not accommodate existing scenery. For the virtual MCP, first pass the following to maker_inspect.

```json
{"basin":{"id":"line","seed":42,"ocean":true,"density":0.85,"balance":0.5,"forest":0.65,"peaks":910,"spacing":740}}
```

Use the inner object with `"op":"basin"` in maker_edit. Use dry_run to verify project capacity. The preview returns modelled capacity, rail length including terminal overruns, maximum track lift and, on the coast, sampled berth depth and fraction of suitable frontage. The site screen assumes a 4 m ship draft with 1 m spare in this simulation. It tests 11 positions per bank. It does not simulate tides, shipping channels or waves.

- Density, forest and balance run from 0 to 1. Higher balance favours the eastern settlement. Building demand uses station access, assumed employment centres, waterfront and street proximity.
- Relief sets local relief amplitude in metres (60–185). Lake sets the approximate short radius in metres (60–96) for inland mode.
- Ocean mode uses a 640 m core with 10 m terrain sampling and 19 neighbouring patches sampled at 20 m. Peaks controls the outer height scale (350–1600 m). Spacing sets approximate ridge spacing (280–1800 m). Actual summit heights and positions depend on the seed and erosion. Grid runoff and downhill sediment redistribution are visual approximations.
- The coast uses 96 m cargo vessels, fixed quay layouts and an animated passenger shuttle. Ships are stationary. The solver assumes two opposed settlements with road grids and straight quays. There is no regional freight economy or automatic worldwide network.
- Run `node tools/basin-smoke.cjs URL coast` on a disposable empty editor for browser checks and captures. Omit coast for the inland version.

### Coastal drainage

The ocean recipe computes a drainage graph on the 20 m regional mesh before splitting tiles. The 640 m port and rail patch is protected. The separate inland lake recipe has no regional river pass. Try maker_inspect with the following arguments.

```json
{"basin":{"id":"line","ocean":true,"seed":42,"density":0.85,"rain":1,"erodibility":1,"catchment":180}}
```

The catchment threshold (40–3000 upstream cells of 400 m² each) determines where visible channels begin. Rain (0–3, zero disables regional rivers) scales effective runoff and channel width. Erodibility (0–2) scales the stream-power step. Both are relative controls. Changing the threshold changes visible channels without rerouting the watershed.

A coastal priority flood resolves depressions. Upstream area accumulates in reverse drainage order. Four implicit stream-power steps use the same graph, with slope failure and downstream sediment transport. The sediment totals cover this interval only, excluding depression filling, preliminary terrain erosion and the final rendered channel cross sections. This is a procedural approximation without geological timescale calibration, fluid dynamics or real-world elevation inputs.

The formulation draws on [Landlab’s Fastscape stream-power model](https://landlab.readthedocs.io/en/latest/generated/api/landlab.components.stream_power.fastscape_stream_power.html) and [erosion and deposition tutorial](https://landlab.readthedocs.io/en/latest/tutorials/landscape_evolution/erosion_deposition/erosion_deposition_component.html). The implementation is native Rust and adds no runtime dependencies.

### Coastal view and terrain lighting

Run `coast line 42 0.85 6 far` on an empty project. The last two arguments are sky samples per regional vertex and distance mode. Use `0 near` for a faster preview. In maker_inspect or maker_edit, add these optional basin fields to the ocean recipe.

- `waves` (0–2, default 1) controls the shoreline retreat approximation. Rock resistance, relative exposure and alongshore redistribution drive beach and cliff profiles. Zero stops this retreat pass. This does not simulate tides or coastal engineering.
- `far` (default true) adds five coarse 100 m patches. The resulting terrain spans 9.6 km across. Only the regional grid computes catchments. The horizon is scenery and its coarse edges can differ from the main mesh between samples.
- `rays` (0–16, default 6) bakes a diffuse sky visibility estimate with one secondary terrain bounce over the 20 m regional grid. Zero skips it. The bake stores one byte per sampled terrain vertex before serialization. The central patch, distant scenery, buildings and trees are outside the bake. Rays exiting the regional grid see open sky. The interactive renderer uses WebGL rasterization.

Testing uses `cargo test --locked`, `node tools/mcp-smoke.cjs` and `node tools/basin-smoke.cjs URL coast`. The MCP test measures the median of five timed inspections per lighting setting after warm-up. These timings exclude rendering.
