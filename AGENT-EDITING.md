# Agent editing

Start with [Phanes Speedrun](skills/phanes-speedrun/SKILL.md). For geometry work use [Model Quality](skills/phanes-model-quality/SKILL.md) and its local catalog audit. For seed control, placement constraints and feedback use [Procedural Intelligence](skills/phanes-procedural-intelligence/SKILL.md).

Inspect the catalog, inspect the scene revision, apply one small batch, then look at the viewport. Capture the same camera before and after a geometry change. Use small revisions for edits the user may want to compare or undo.

With the editor running on port 8741:

```powershell
node tools/maker-client.cjs catalog http://127.0.0.1:8741
node tools/maker-client.cjs inspect http://127.0.0.1:8741
node tools/maker-client.cjs apply http://127.0.0.1:8741 '{"base_revision":0,"ops":[{"op":"add","object":{"id":"demo-condenser","prefab":"condenser","position":[8,3,0]}},{"op":"snap","id":"demo-condenser","target":"homes-east","face":"left","gap":0.02}]}'
```

Use the actual revision from inspect. The inspect command returns the compact object list, revision and statistics. Raw geometry is available through the native scene endpoint when a renderer needs it.

| Operation | Fields |
| --- | --- |
| add | object with id, prefab and position in metres; optional yaw in degrees, scale and hex color |
| set | id and any of position, yaw, scale, color; use color `prefab` to restore the original material |
| remove | id |
| duplicate | id, new_id, offset in metres |
| pattern | base object, count [x,z], spacing [x,z]; generated IDs end with -x-z |
| snap | id, target, face and optional nonnegative gap in metres |
| clear | Empty the scene as an undoable batch |

Snap uses axis-aligned bounds derived from the transformed prefab geometry. Top, bottom, left, right, front and back are world-space faces. The engine centers the remaining axes on the target. Review the result at the intended camera scale, especially for curved shapes.

On a stale revision, inspect the scene again and recompute the edit. On rejection, the previous revision and saved scene remain intact.

## Low-cost visual review

Use `maker_preview` with the object ID and view iso, front or top. Use `maker_inspect` for numeric details. It isolates the requested object and leaves the saved scene unchanged. Use a full viewport screenshot for environment or composition reviews. Call a vision model only after the deterministic inspection leaves a visual question.

## Cheap path for larger scenes

Start with the ranked shortlist. `maker_catalog` returns five IDs, sizes and part counts by default. Query a specific object with `maker_inspect`, which returns up to twelve matches by default. Mutations return counts and at most eight example IDs rather than sending the complete geometry delta into the model.

Save a set once and reuse it. `remember` anchors the assembly at the first selected object's location and stores member transforms relative to that point. `stamp` rotates and scales the assembly together and can repeat it across a grid. Both are normal revision-checked, undoable edits. Assemblies persist in the native project file.

```json
{"op":"remember","id":"balcony-kit","name":"Balcony Kit","ids":["window-1","condenser-1"]}
{"op":"stamp","id":"building-row","assembly":"balcony-kit","position":[0,2,0],"count":[12,3],"spacing":[4,5]}
```

Use `maker_copy_assembly` to copy a saved assembly directly between two running local Maker projects. It takes the source URL, destination URL, assembly ID, optional new ID, and destination revision. The tool returns only a summary, and an existing destination assembly is preserved. In the viewport, `remember balcony-kit window-1 condenser-1` and `stamp balcony-kit 0 2 0` are shortcuts for the same operations.

Run `node tools/cheap-smoke.cjs` after building to compare the JSON request sizes for equivalent scenes and verify cross-project reuse. The harness reports bytes, not model tokens.

On the local 200-object fixture, the explicit edit and reusable stamp produced identical saved object maps. With the offline o200k_base tokenizer, the serialized edit fell from 7,209 tokens to 45 on reuse, or 79 with the one-time remember command. The 100-item catalog was 7,599 tokens and the tested AC shortlist was 123. These are payload counts, not provider billing or model latency measurements.


## Virtual MCP group workflow

1. Search `maker_catalog` with `{"kits":true,"query":"market","sheet":true}` or search ordinary prefabs and saved assemblies by omitting kits. Read dimensions before choosing spacing.
2. Read the current revision from `maker_inspect`. Preview a candidate with `maker_edit` using the actual revision. Omit view when counts alone answer the question.

```json
{"base_revision":0,"dry_run":true,"view":"iso","ops":[{"op":"stamp","assembly":"kit:tide-market","id":"quay","position":[0,0,0],"count":[3,2],"spacing":[11,7]}]}
```

3. Remove dry_run to commit once. A conflict requires fresh inspection. Target all IDs matching the exact prefix plus three numeric grid/member indices using `{"op":"transform","prefix":"quay","offset":[0,1,0],"yaw":15,"scale":1.1}`. This selector matches names, including manually created matching IDs. Review changed_count in a dry run first.
4. For an explicit group, use `{"op":"transform","ids":["bridge","ferry"],"offset":[1,0,0]}`. Optional pivot overrides the mean of member positions. Order is uniform scaling, Y rotation in degrees, then world translation in metres. Inspect up to 256 IDs together via `maker_preview` with ids, revision and view.
5. Save a reusable snapshot with `{"op":"remember","id":"crossing","name":"Crossing","ids":["bridge","ferry"]}`. The first member anchors the assembly. Stamp with the same syntax as a kit, using assembly `crossing`. A stamp accepts up to 4,096 cells within scene limits. The browser draft preview caps changed geometry at 24,000 parts.

## Lake studies

Open Build → Lake studies or type `explore a lake between two cities`.
The editor shows two ranked candidates and one wildcard. Prefer compares the
chosen recipe to both alternatives and advances the seed. Build commits only
the selected map. Undo and Reset preferences affect project-local state.

In virtual MCP call `maker_inspect` with
`{"choices":{"id":"valley","seed":42,"text":"a lake between two cities"}}`.
Only three recipes cross the boundary. Pass a returned op unchanged to
`maker_edit` with the returned revision and dry_run before building. For
explicit preference feedback, send `{"op":"prefer","seed":42,"winner":1,"loser":0}`
inside the edit ops array, using the **batch** seed and actual candidate
indices, never the candidate's terrain seed or display rank. Reset with
`{"op":"reset_taste"}`. Synthetic votes belong in disposable test projects.

This is an online pairwise logistic model over five normalized recipe features.
It scores 23 candidates, reserving index 23 as a wildcard. A fresh project
starts with tied scores. The model observes only size, density, hill amplitude,
shoreline roughness and axis. It cannot see pixels, infer a road network,
or learn new language. The browser generates three maps for plan views.
MCP ranking skips geometry. The map marks approximate object centers and
terrain samples, not precise building footprints or road boundaries.

## Tower studies

Use **Build → Tower studies** or enter `explore towers`. Each study shows two
ranked designs and a wildcard. Previews render the actual Rust loft geometry
with independent framing. Compare the slab count for scale. **Build** places
the selected recipe at the current camera target projected onto y=0. Use an
empty site. **Prefer** updates the local tower weights, then shows a new batch.
Lake preferences stay separate. Undo or reset the tower preferences to revert.

Use `maker_inspect` with
`{"choices":{"architecture":true,"seed":42,"id":"west","origin":[0,0,0]}}`.
The response contains a revision and three ready-to-run loft operations with
predicted part and slab counts. Use `maker_edit` with dry_run before committing.
For explicit feedback, send `{"op":"prefer_tower","seed":42,"winner":1,"loser":0}`
with the batch seed and returned indices. Use `reset_tower_taste` to clear
tower preferences only. Both changes use the normal revision and undo rules.

The five weights cover density, base profile, crown profile, twist magnitude
and handedness. Orientation and furniture are fixed within a batch so the
comparison is about geometry. The ranker does not learn from screenshots.

## Exterior kits

Use `maker_inspect` with
`{"facade_kit":{"id":"front","piece":"balcony","count":12,"width":5,"finish":"brick","seed":42}}`
to get the part count per definition, expanded instances and total span.
Use the same fields with `"op":"facade_kit"` in a revision-checked
`maker_edit`. Choose picture, bedroom, office, balcony, entry, shop,
vent, stair or cornice. Width is 4–7 m. Each strip has 1–32 bays with
a shared editable `kit-<id>` model. Position is the first bay center at
slab base, +X advances along the row, +Z faces out, and yaw is degrees.
These are standalone panels. They do not cut holes in existing walls.
The browser gallery uses opaque glass swatches for legibility.

For a window panel, use a `piece` from the `windows` list on
`maker_inspect` with `facade_kit`. A scheme can use any of those names
as `window`. Choose `wildcard` for role-aware selection by column.
The preview reports `window_counts` for styled bays. These windows
never replace the main entrance, ventilation grilles or balcony doors.

A scheme accepts `finish` (limestone, brick or graphite) and
`balconies` (0–1 probability per eligible column). By default lounge
and living stacks get decks, bedroom stacks have a 37% chance.
Ground and nonresidential rooms are excluded. The preview reports
`balcony_count` and `balcony_depth_m`. Plate area excludes the decks.

## Furniture and building schedules

Use `maker_edit` with the current base revision and `ops` such as
`[{"op":"arrange","id":"demo-0-0","seed":42,"lifestyle":"cinema","density":0.85}]`.
This replaces the generated furniture on one unshared fitted loft floor.
Use `side` west or east to restrict the change. Living rooms accept cinema,
reader or seeded wildcard. Density 0..1 changes optional accessories in
steps, scaled to the projected footprint. Preview with dry_run first.
Inspect circulation for estimated area_m2 and area_ft2 inside the
faceted envelope, before subtracting furniture. Collision bounds are
approximate. Overrides on furniture must be reset first.

For modular housing, preview
`{"scheme":{"id":"wing","kind":"mixed","floors":4,"bays":5,"seed":42}}`
with maker_inspect. Add `"op":"scheme"` to the inner object to build it.
Kinds include apartment, hotel, mixed, retail and office. Choose 2..24
levels and 3..16 bays. A single-loaded hall runs along local minus Z.
The origin is 2 m inside the west and rear edges of the room strip.
Columns align vertically. Width follows the largest use in each stack
and depth varies by seed. Read `bays_m` and `room_clear_m2` in column
order for dimensions and clear floor areas. Use `"spiral":true` for a
spiral instead of return flights. Each level has a 3.2 m floor pitch. Gross area includes both end
cores. `{"op":"lift","id":"wing","floor":2}` relocates the car and
opens the destination landing instantly. Floor numbers start at zero.
These schematic rooms use separate modules from fitted lofts.
They do not use the loft walk solver.

Apartment schemes pair bays above the ground floor by default. Use
`"suites":false` for the previous independent bays. Mixed schemes can
opt in with `"suites":true` for floor indices 2 and above. Each pair
has one entrance to a lounge with a kitchenette, a connecting opening
to a private bedroom and a partitioned bath. Odd end bays provide
utility space. Inspect `suites` for each entry column, bedroom column
and combined area before interior bath partitions. An example preview is
`{"scheme":{"kind":"apartment","id":"home","seed":42,"floors":3,"bays":5}}`.
The browser command `section home 1 0` clips the scene above level 1
and frames columns 0 and 1. This is a local view change with no saved
project edits. Use `section off` to restore the prior view.

## Room circulation

In Tower studies choose **Floor plan** to inspect the first ground floor.
Green lines lead to the stair approach. **Reroll rooms** changes only the
room seed for that candidate. Build preserves that seed. The orange path
shows the ground-floor exit. The room count covers all occupied floors
in both towers when the recipe generates a pair.

For a fitted loft created with ID `study`, pass
`{"circulation":"study-0-0"}` to `maker_inspect`. The two suffixes are
zero-based tower and floor indices. Each room has a local side, function,
reachability and path length. The graph lists passable edges to the landing.
Use `maker_inspect` with `{"model":"study-0-0","part":"*"}` to list editable
parts. After editing a partition or furniture, inspect circulation again.

The Rust check uses a 10 cm grid in local coordinates and a 35 cm margin
around floor-model obstacles. It measures routes from a point just inside
each room to the stair approach, excluding the shaft. The search considers eight directions and
rejects diagonal shortcuts across blocked corners. Nearby non-terrain props
also affect the grid. `nearby_obstacles` lists up to 16 contributing object
IDs. Tilted props use conservative bounding boxes. Stair clearance is evaluated separately by `routes`. It applies to
new fitted lofts only. Economy and exterior-only models omit room geometry.

### Entrance access and room feedback

Pass `{"routes":"study-0"}` to `maker_inspect` for the first tower or
`{"routes":"study-1"}` for the second. Each row in `west_east_by_floor`
contains the two room access flags starting on the ground floor. Each
landing requires a connected chain of generated stair modules and the
ground-floor approach to the entrance. A displaced tread invalidates
its flight and the levels above. Inspect individual rooms with
`{"circulation":"study-0-0"}` to distinguish a blocked room from a
broken stair chain. The graph checks generated modules against their
expected geometry. Do not use it as a physical or building-code assessment.

For an explicit choice between two automatic room seeds, pass
`{"op":"prefer_rooms","winner":43,"loser":42}` in a revision-checked
edit. Use the actual room seeds, not the tower candidate indices.
`reset_room_taste` clears room preferences alone. The learner scores
the first ground-floor room pairing, palette, furniture width and
door alignment. For each new study batch it ranks 24 room seeds and
leaves the wildcard untrained. Other floors derive their own layouts
from the chosen seed. Per-room placement is procedural.

### Stair traversal

The routes query also samples the ground approach, spiral treads and
departure onto each occupied floor. A complete flight uses 145 samples.
The walker assumes a 0.30 m radius, 1.85 m height and a maximum 0.22 m rise.
These are preview settings. They do not represent a building standard.
A probe requires foot support and tests a vertical cylinder against conservative
oriented bounds of nearby solid parts. It ignores terrain and treats the
stair opening separately. The lower leg zone allows adjacent treads.
This is a fixed path, without dynamics or alternative route search.

`samples` counts checked positions up to the first failure. `obstruction`
reports a sampled failure and can be null when the structural check fails
before sampling. Negative sample indices are on the approach. For
example, `clearance at sample 33 against beam/p0` identifies a nearby
object and its resolved part index. Inspect and correct the obstruction
before rerunning. Older lofts without the new entry platform may fail
support checks. Existing projects are never silently rebuilt.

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

## Build a model from short phrases

Any worker can use the existing virtual MCP. Preview with maker_inspect under forge. Submit the same fields plus op forge in maker_edit. Keep the ID stable. Inspect the result via model forge-ID. Reuse the definition via add. Use replace only to regenerate all linked instances, preserving their transforms. For small changes use edit_part on g0-0, g0-1, g1-0 etc. Rows and copies count from zero. Reordering rows may change the meaning of overrides.

```json
{"op":"forge","id":"rail","text":"row 6 posts at 0 0.5 0 size .06 1 .06 step 1 0 0 iron; pipe from 0 1 0 to 5 1 0 .08 brass","position":[0,0,0]}
```

Editor equivalent is forge rail followed by the text. Use reforge rail followed by revised text to update it. The four whole-phrase shortcuts are ancient shrine, medieval gate, modern bus stop and creepy sci-fi pod. Otherwise combine clauses separated by semicolons. XYZ, SIZE and STEP each take three numbers in metres. Optional yaw is in degrees.

* SHAPE XYZ SIZE COLOR [yaw]
* pair SHAPE XYZ SIZE COLOR [yaw] reflects the centre and heading across local X=0 for symmetric primitives
* row N SHAPE XYZ SIZE STEP COLOR [yaw]
* ring N SHAPE XYZ SIZE RADIUS COLOR [yaw]
* beam or pipe followed by two or more XYZ points, thickness and color

Colors accept #rrggbb, brass, iron, wood, stone, glass, ice, cloth and alert. Use pane for transparent geometry. A single recipe accepts up to 8192 bytes and 128 expanded parts. Optional scale 0.1–20 is baked into geometry. Preview reports conservative bounds. Use maker_edit dry_run for full transaction checks. These are deterministic commands, with no external inference or worker launch.

## Modular architecture for workers

1. Query maker_catalog with `{"architecture":true,"query":""}` for names, or query `"scifi"`, `"window"` or `"*"` with max_parts, offset and limit for compact [style, piece, seed-zero part count] rows.
2. Preview with maker_inspect `{"kit":{"id":"hall","text":"timber window door window / 3 roofs","seed":1}}`. Use the actual returned cost for nonzero seeds.
3. Submit the same fields with op kit and an optional max_parts budget via maker_edit. At most 256 modules. Scale 0.25–4, yaw in degrees and position in metres. ID-floor-column starts at 0-0. Repeat counts 1–32 and / between rows. Mixed styles persist until changed. Plan holds open shells and props, without automatic connectivity or support checks.
