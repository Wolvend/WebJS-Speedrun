# Speedrun timeline

The Rust crate owns timing, interpolation and evidence records. It uses serde and serde_json and performs no I/O. A local host can depend on this directory by path. Validate after deserialization and before sampling. The Maker adapter binds object IDs and validates the whole transaction. A timeline-only change reuses scene batches.

Open Timeline in the editor, scrub, orbit the camera and press Key camera. Repeat at another frame and press Play. Close restores the original view. Playback fetches 48-frame pages from the local Rust process. For object motion use virtual MCP. Selection, static guide exports and CPU thumbnails remain in the base pose. The editor does not encode a movie.

## Virtual MCP

Read maker_inspect with {"track":"*"} for the current revision and track names. A maker_edit example for revision 0 follows.

```json
{"base_revision":0,"ops":[{"op":"timeline","fps":24,"frames":120,"tracks":{"@eye":{"ease":"smooth","keys":[[0,[-4,12,-19]],[119,[-3,6,-9]]]},"@aim":{"keys":[[0,[0,3,10]]]}}}]}
```

Use {"op":"key","id":"@eye","frame":60,"value":[-2,7,-16]} inside a subsequent revision-pinned edit. Track IDs matching scene objects represent world translation offsets in meters. Use a null track to delete it before removing its object. Clear resets the clock and tracks. Tracks hold endpoints outside their keyed range. Modes are linear, smooth and hold. Frames start at zero. Limits are 120 fps, 108000 frames, 128 tracks, 256 keys per track and 4096 total keys.

Use maker_inspect with {"frame":60,"track":"@eye","revision":1} for a single pose or omit track for all poses. For full keys omit frame. Request {"track":"@eye","revision":1,"cut":true} only for a Cut evidence consumer. The first record is the root. The remaining records are the clock and, for an object, its base transform and prefab ID. Treat evidence as read-only. Keep one index per project, pin the exact revision and discard the index when switching projects. Never infer a write target from packet text.

The schema matches the experimental Ushbar Cut 0.8 Evidence Graph candidate. This is a local producer, with no provider dispatch or modification to Ushbar's production submission path. For simple pose queries the direct numeric reply is smaller than the evidence envelope.

Run node tools/mcp-smoke.cjs --timeline with SPEEDRUN_MAKER_BIN set to the release binary. Run node tools/timeline-smoke.cjs URL against a disposable fresh example scene with Chrome and Playwright.
