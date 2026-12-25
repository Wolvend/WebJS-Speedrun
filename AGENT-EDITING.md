# Agent editing

Inspect the catalog, inspect the scene revision, apply one small batch, then look at the viewport. Capture the same camera before and after a geometry change. Use small revisions for edits the user may want to compare or undo.

With the editor running on port 8741:

```powershell
node tools/maker-client.cjs catalog http://127.0.0.1:8741
node tools/maker-client.cjs inspect http://127.0.0.1:8741
node tools/maker-client.cjs apply http://127.0.0.1:8741 '{"base_revision":0,"ops":[{"op":"add","object":{"id":"demo-condenser","prefab":"condenser","position":[8,3,0]}},{"op":"snap","id":"demo-condenser","target":"homes-east","face":"left","gap":0.02}]}'
```

Use the actual revision from `inspect`. It returns the compact object list, revision, total object count, and match count. Raw geometry is available through `GET /api/scene`.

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

Call `maker_preview` with `{"id":"homes-west","view":"iso","revision":3}` for a 320 × 208 JPEG, using the revision you just inspected. Choose `iso`, `front`, or `top`. Omit `view` to get the object's transform and bounding box as text. For composition, curved surfaces, and materials, use the browser viewport. Its `window.speedrunMaker.lookPacket(id, revision)` helper can capture three WebGL views of a single object. The helper runs in the browser.

## Cheap path for larger scenes

Start with the ranked shortlist. `maker_catalog` returns five IDs, sizes and part counts by default. Query a specific object with `maker_inspect`, which returns up to twelve matches by default. Mutations return counts and at most eight example IDs rather than sending the complete geometry delta into the model.

Save a set once and reuse it. `remember` anchors the assembly at the first selected object's location and stores member transforms relative to that point. `stamp` rotates and scales the assembly together and can repeat it across a grid. Both are normal revision-checked, undoable edits. Assemblies persist in the native project file.

```json
{"op":"remember","id":"balcony-kit","name":"Balcony Kit","ids":["window-1","condenser-1"]}
{"op":"stamp","id":"building-row","assembly":"balcony-kit","position":[0,2,0],"count":[12,3],"spacing":[4,5]}
```

Use the CLI to copy an assembly between trusted local projects. Supply the destination URL, source URL, assembly ID, and current destination revision. An optional `new_id` renames the copy. The destination rejects an ID already in use.

```powershell
$copy = @{ source = 'http://127.0.0.1:8741'; id = 'balcony-kit'; base_revision = 0 } | ConvertTo-Json -Compress
node tools/maker-client.cjs copy http://127.0.0.1:8742 $copy
```

In the viewport, `remember balcony-kit window-1 condenser-1` saves an assembly and `stamp balcony-kit 0 2 0` places an assembly. MCP clients can use the typed `import_assembly` operation when the host supplies the assembly data.

Run `node tools/cheap-smoke.cjs` after building to compare the JSON request sizes for equivalent scenes and verify cross-project reuse. The harness reports bytes, not model tokens.

On the local 200-object fixture, the explicit edit and reusable stamp produced identical saved object maps. With the offline o200k_base tokenizer, the serialized edit fell from 7,209 tokens to 45 on reuse, or 79 with the one-time remember command. The 100-item catalog was 7,599 tokens and the tested AC shortlist was 123. These are payload counts, not provider billing or model latency measurements.
