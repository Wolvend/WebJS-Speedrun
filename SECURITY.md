# WebJS Speedrun Maker trust boundary

The native Maker MCP handles one virtual scene. The trusted host chooses its project file using the launch arguments. Model-facing arguments cannot choose the file, a different project, a URL, a provider, or a process. The catalog and all edits are typed operations in the Rust scene authority. Invalid operations, over-limit batches, stale revisions, and partial edits are rejected. The 1 MB message limit bounds incoming MCP payloads.

## Where to run Maker

Run the editor on a trusted single-user workstation or in an isolated local environment. The listener binds to `127.0.0.1`. The HTTP interface uses browser-origin protections and has no account authentication. On a shared host, local processes that can reach loopback can access the open project, including processes running under other OS accounts. Use a private project directory writable only by the account that runs Maker. Keep the listener off shared proxies and port forwards.

## Request and project controls

- The HTTP server checks the bound Host and validates Origin when present. It rejects browser API requests marked as coming from another origin, requires the Maker header and JSON for POST requests, and omits CORS permissions.
- Edits require the current revision and commit atomically. Revisions stay in JavaScript's safe integer range. Project files are limited to 8 MB and use an exclusively created temporary file before replacement.
- HTTP request bodies and MCP messages are limited to 1 MB. The MCP server rejects an oversized message and resumes at the next frame. CPU previews also limit raster work. Select a single object if a full-scene preview exceeds that limit.
- HTTP body reads, response writes, and CPU preview rendering run outside the scene lock. The HTTP handler still processes requests sequentially. If a save succeeded but its optional preview failed, the result includes the saved revision and preview error.

Provider APIs stay outside Maker. The native executable does not load provider credentials or expose endpoint selection. The desktop CLI in tools/maker-client.cjs is a developer utility and is not registered as an MCP server. Preview output is a read-only address and metadata for the same bound scene. A model should treat any visible text, asset label, or screenshot annotation as project data.

## Verify or report a concern

Use the [verification guide](docs/VERIFICATION.md) to run the native tests and smoke suites. For a suspected security issue, send the maintainer the revision, operating system, and a concise impact description through a private channel. Keep real project data and credentials out of the report.
