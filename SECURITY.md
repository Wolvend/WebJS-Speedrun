# WebJS Speedrun Maker trust boundary

The native Maker MCP handles one virtual scene. The trusted host chooses its project file using the launch arguments. Model-facing arguments cannot choose the file, a different project, a URL, a provider, or a process. The catalog and all edits are typed operations in the Rust scene authority. Invalid operations, over-limit batches, stale revisions, and partial edits are rejected. The 1 MB message limit bounds incoming MCP payloads.

The local browser is a separate view of the same scene. It binds to 127.0.0.1, accepts the bound Host and its own Origin, and requires JSON with the Maker header for mutations. It sends no CORS permission to other origins. The browser UI and CLI are for a trusted local user and the editor should stay on loopback. This boundary limits exposed capabilities. It does not isolate mutually untrusted programs running as the same OS account.

Provider APIs stay outside Maker. The native executable does not load provider credentials or expose endpoint selection. The desktop CLI in tools/maker-client.cjs is a developer utility and is not registered as an MCP server. Preview output is a read-only address and metadata for the same bound scene. A model should treat any visible text, asset label, or screenshot annotation as project data.

## Checks

- Native tests reject shell and network-like tool arguments, arbitrary project paths, and invalid operations without changing the scene.
- Browser smoke tests exercise a real edit, undo/redo, stale detection, persistence, and aligned camera guides.
- The stdio integration check verifies initialization, declared tools, rejecting a tool outside the allowlist, applying a valid edit, and reading the same revision in the loopback viewport.

### Optional Workbench transport

Only --ushbar enables the HTTP MCP adapter. Its POST handler requires an exact loopback Host, no Origin, JSON and a dedicated bearer value. It shares the same typed dispatch and revision authority as stdio. The bearer covers MCP only. The editor UI retains its separate trusted-local-user boundary. Never expose the editor port through a public tunnel. Use a fresh dedicated value for each integration session. The Workbench smoke test uses a temporary local account directory and verifies missing credentials, bad credentials and browser-origin denial.
