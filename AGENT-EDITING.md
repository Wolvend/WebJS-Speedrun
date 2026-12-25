# Agent editing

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

Use the installed `maker_look` MCP tool with the object ID and an optional expected revision. It returns one 912 × 232 JPEG of three-quarter, front and top views plus the exact transform, metre-space bounds and primitive count. It isolates the requested object and leaves the saved scene unchanged. Use a full viewport screenshot for environment or composition reviews. Call a vision model only after the deterministic inspection leaves a visual question.
