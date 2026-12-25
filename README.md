# WebJS Speedrun Maker

A Rust-first scene engine and local Three.js editor for fast, observable AI modeling. Scenes have stable object IDs, revision-checked edit batches, persistent JSON, and undo/redo within a running session. The browser uses chunked instancing and only rebuilds batches changed by an edit. It runs offline after building.

| What you want to do | Where to start |
| --- | --- |
| Build a scene, preview a change, or export camera guides | [Maker workflow](docs/WORKFLOW.md) |
| Edit with a local script or MCP client | [Agent editing](AGENT-EDITING.md) |
| Review local access, file handling, or resource limits | [Security model](SECURITY.md) |
| Reproduce the build, integration checks, and browser checks | [Verification guide](docs/VERIFICATION.md) |

## Open the editor

Build with stable Rust and Cargo.

```powershell
cargo build --release --locked
.\target\release\speedrun-maker.exe --project projects\floodgate.json --port 8741
```

Open the printed loopback URL. A new project starts with the canal layout. Add `--empty` when creating a blank project. Choose a prefab, click to place it, and adjust the result in Properties. [Model catalog](MODEL-CATALOG.md) lists all 100 placeable types.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Search commands, scene objects, or models |
| 1 / 2 / 3 / 4 | Orbit / Move / Array / Snap |
| F | Frame selection |
| Ctrl+D | Duplicate selection |
| Delete | Remove selection |
| Ctrl+Z / Ctrl+Shift+Z | Undo / redo |
| Arrow keys | Nudge selected object on the ground plane |
| [ / ] | Rotate selected object by 15 degrees |
| Esc | Cancel placement |

Try `place air conditioner`, `add condenser 2 1 4`, `grid bollard 4 3 2 3`, `district`, or `snap condenser-1 homes-west right` in the command field. It also accepts a JSON array of typed operations. Guide export produces synchronized RGB and linear depth PNGs with a camera manifest.

## Trusted local HTTP and CLI

- `GET /api/health` identifies the local engine.
- `GET /api/catalog` returns 100 IDs, categories, primitive counts and bounds.
- `GET /api/scene` returns the objects, instanced geometry and current revision.
- `POST /api/draft` takes the edit payload and returns changed geometry for a non-persistent layout preview.
- `POST /api/edit` takes `{ "base_revision": 0, "ops": [...] }`. A bad operation rolls back the full batch. A stale revision receives HTTP 409. The response includes changed objects and geometry chunks.
- `POST /api/undo` and `POST /api/redo` take `{ "base_revision": 1 }`.
- `GET /api/project` retrieves the native project representation.

Local POST requests use `Content-Type: application/json` and `X-Speedrun-Maker: 1`. Run the editor on a trusted single-user host. See [agent editing](AGENT-EDITING.md) for CLI examples. The editor exposes `window.speedrunMaker` for inspecting state, applying operations and capturing the active camera.

## Virtual Maker MCP

Run the native executable as a stdio server with an explicit Maker project file:

```powershell
codex mcp add webjs-maker -- C:/path/to/speedrun-maker.exe --mcp --project C:/path/to/projects/virtual.json
```

The stdio tools operate on the project chosen by this trusted launch command. Use `maker_catalog` to find models, `maker_inspect` to get the current revision, `maker_edit` to apply a batch, and `maker_history` with `{"base_revision": N, "action": "undo"}` or `"redo"`. Use `maker_preview` with `{}` to get the bound viewport address and scene statistics. See the [security model](SECURITY.md) for the tool boundary.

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

Search uses local word associations. Try HVAC, seating, tropical, hospital, underwater or skyline. Omit `sheet` and `view` for text-only replies. Catalog search defaults to five results and allows up to 24 in text or five in a sheet. Scene inspection defaults to 12 objects and allows up to 48.

## Agent guidance

Use the [agent mission prompt](AGENT-MISSION.md) when assigning scene or engine work. The [50-item roadmap](SPEEDRUN-50.md) covers iteration, visual quality, token use, engine performance, and screenshot grounding.

## Verify

```powershell
cargo test --locked
cargo build --locked --release
node tools/mcp-smoke.cjs
node tools/cheap-smoke.cjs
```

The [verification guide](docs/VERIFICATION.md) covers the browser smoke suite and geometry benchmark. Project files persist the latest committed scene. Undo and redo history is session-local. Character models are blocking proxies. The bundled Three.js build is provided under its [MIT license](web/vendor/three-LICENSE.txt).
