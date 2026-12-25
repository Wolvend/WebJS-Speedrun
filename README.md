# WebJS Speedrun Maker

A Rust-first scene engine and local Three.js editor for fast, observable AI modeling. Scenes have stable object IDs, revision-checked edit batches, persistent JSON, and undo/redo within a running session. The browser uses chunked instancing and only rebuilds batches changed by an edit. It runs offline after building.

## Open the editor

Build with stable Rust and Cargo.

```powershell
cargo build --release --locked
.\target\release\speedrun-maker.exe --project projects\floodgate.json --port 8741
```

Open the printed loopback URL. A new project starts with the canal layout. Add `--empty` when creating a blank project. Choose a prefab, click to place it, and adjust the result in Properties. [Model catalog](MODEL-CATALOG.md) lists all 100 placeable types.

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

## Agent entry points

- `GET /api/health` identifies the local engine.
- `GET /api/catalog` returns 100 IDs, categories, primitive counts and bounds.
- `GET /api/scene` returns the objects, instanced geometry and current revision.
- `POST /api/edit` takes `{ "base_revision": 0, "ops": [...] }`. A bad operation rolls back the full batch. A stale revision receives HTTP 409. The response includes changed objects and geometry chunks.
- `POST /api/undo` and `POST /api/redo` take `{ "base_revision": 1 }`.
- `GET /api/project` retrieves the native project representation.

Local mutations use `Content-Type: application/json` and `X-Speedrun-Maker: 1`. See the examples in [agent editing](AGENT-EDITING.md) or use `node tools/maker-client.cjs`. The editor exposes `window.speedrunMaker` for inspecting state, applying operations and capturing the active camera.

## Verify

```powershell
cargo test --locked
.\target\release\speedrun-maker.exe --benchmark
```

The native benchmark builds a deterministic scene of at least 100,000 primitives. It measures Rust geometry compilation. Viewport frame rate depends on the browser, GPU, resolution, and view. Project files persist the latest committed scene. Undo and redo history is session-local. Character models are blocking proxies. The bundled Three.js build is provided under its [MIT license](web/vendor/three-LICENSE.txt).
