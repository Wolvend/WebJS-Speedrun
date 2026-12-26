---
name: phanes-speedrun
description: Build, edit, inspect, benchmark or extend Phanes Speedrun (WebJS-Speedrun), its Rust scene editor, browser UI and virtual maker MCP. Use for project-specific 3D work and for routing to the model or generator skills.
---

# Phanes Speedrun

Start with the smallest operation that produces an editable result. When working on the engine, locate the checkout by Cargo.toml, src/main.rs, web/app.js and AGENT-EDITING.md. Read the current MCP definitions in src/mcp.rs when examples differ from the running tool. Do not assume a port, project or device. A browser demo and a virtual MCP server may own different projects.

## Pick the path

- For a family of reusable models, style changes or geometric defects, use `phanes-model-quality`.
- For seed design, prompt interpretation, learned preferences, distribution or placement logic, use `phanes-procedural-intelligence`.
- For a scene edit, start with the existing virtual tools. For a feature that does not exist, implement the smallest shared Rust operation, expose it through the editor and virtual MCP, and test both. Keep the virtual scene boundary data-only. Never add arbitrary execution, external fetching or host file access to a scene operation.

## Short edit loop

1. Call maker_inspect for revision, IDs and relevant bounds. Request help for model, build, world, edit or timeline only when needed. Check the active server's schema. Record a camera and baseline before a comparison.
2. Search maker_catalog with a short query and small limit. Use architecture true and empty query for style and piece names, then a specific query with max_parts. Use stock for the asset database. Reuse an existing model or assembly when suitable.
3. Choose an operation. Use kit for modular rows, forge for custom geometry, scheme for fitted wings, facade_kit for corners, loft or skyline for towers, compose for supported spatial relations. Use pattern or linked instances for repeats. Inspect the requested recipe before expanding it.
4. Send maker_edit with the current base_revision, a small ops array and dry_run true. Check the proposal, then submit once without dry_run. On stale state, inspect again and reconcile. After an uncertain response, check for the requested IDs before retrying.
5. Use maker_preview with one ID or a small group, front, iso or top. Reuse framing. Request a full browser view when judging context, lighting or interactive controls. Check fresh revision and geometry after committing. Use maker_history only for the intended change.

Example kit operation

```json
{"op":"kit","id":"court","text":"timber window door window / 3 windows / 3 roofs","seed":42,"max_parts":240}
```

Kit uses metres, +Y up and +Z frontage. The first bay is centred on the supplied position. Each column advances 4 m and each level 3.2 m before scale. IDs are id-floor-column, zero based. Open shells require further work for enclosure. Snap uses transformed bounding boxes. Verify the actual corners when rotated.

## Verify engine changes

Run focused Rust tests then cargo test --locked. Build an updated binary before browser tests. Set SPEEDRUN_MAKER_BIN to that binary and WEBJS_PLAYWRIGHT to a local Playwright package when needed. Run node tools/mcp-smoke.cjs, then the relevant browser smoke on a disposable empty project. Read each script before running it. The architecture and home scripts place models and use undo. Keep them away from user projects.

Report the seed, tested build, affected project, observed limitations and actual visuals. Separate generation time, MCP overhead and frame time. Do not infer GPU performance from a Rust microbenchmark. Keep private paths, saved scenes and local logs out of commits. Apply the user's paid-model-routing skill before any discretionary metered model or worker call.
