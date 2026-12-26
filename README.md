# WebJS Speedrun Maker

A Rust-first scene engine and local Three.js editor for fast, observable AI modeling. Scenes have stable object IDs, revision-checked edit batches, persistent JSON, and undo/redo within a running session. The browser uses chunked instancing and only rebuilds batches changed by an edit. It runs offline after building.

## Generate a region

Open **Build → World generator**. Preview a seed before adding the region. Wildcard cycles through forest, woodland edge, village, city and megacity using the seed modulo five. Change the color seed independently to compare paint schemes with fixed geometry. The 156 base models include geology, working harbor, civic, street, transport and vegetation assets. Variations reuse cached geometry recipes.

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

Open the printed loopback URL. A new project starts with the canal layout. Add `--empty` when creating a blank project. Choose a prefab, click to place it, and adjust the result in Properties. [Model catalog](MODEL-CATALOG.md) lists all 104 placeable types.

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
