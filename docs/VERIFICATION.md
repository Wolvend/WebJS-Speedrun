# Verify a Maker change

Run the commands from the repository root. Use stable Rust and Cargo. The CLI and MCP checks use Node.js with native `fetch`. The commands below were exercised with Rust 1.97 and Node.js 24 on Windows.

```powershell
cargo test --locked
cargo build --locked --release
node tools/mcp-smoke.cjs
node tools/cheap-smoke.cjs
```

| Check | Expected result |
| --- | --- |
| Rust tests | Project save and reload, atomic edits, revision limits, incremental geometry, MCP capabilities, and preview work boundaries pass. |
| Release build | Cargo produces `target/release/speedrun-maker`, with `.exe` on Windows. |
| MCP smoke | The server advertises five tools, rejects unsupported operations and oversized messages, continues the session, and exposes the same revision to the browser. It also checks browser request rules and confirms that an HTTP draft leaves the project untouched. |
| CLI smoke | Catalog search, assembly persistence and transfer, duplicate rejection, rollback, and undo pass. It reports serialized payload sizes in bytes. |

The smoke programs launch their own loopback processes and use temporary project files. Set `SPEEDRUN_MAKER_BIN` to test a different compiled executable.

## Browser smoke

Use an available Playwright installation and a Chromium-compatible browser. Set `WEBJS_PLAYWRIGHT` to the installed module path if Node cannot resolve `playwright`. On Windows the script defaults to Chrome under Program Files. Set `WEBJS_CHROME` to use a different executable.

```powershell
node tools/smoke.cjs
```

The suite checks workspace search, layout preview and apply, undo and redo, revision conflicts, the AI brief, and aligned camera exports. A Playwright or browser startup error means this suite did not run.

## Geometry benchmark

```powershell
.\target\release\speedrun-maker.exe --benchmark
```

On other platforms run `./target/release/speedrun-maker --benchmark`. This builds a deterministic scene of at least 100,000 primitives and reports full and incremental geometry compile timings. Measure viewport frame rate separately with the target browser and GPU.

## Daybreak review

Record the run ID, scanned commit, path scope, and terminal status when using a scan as review evidence. Review findings against the proposed changes and rerun on the proposed revision if you need scan coverage for that revision. Keep detailed vulnerability evidence in the authorized review channel.
