# WebJS Speedrun Maker | Implementation prompt

## Mission

Build a Rust-native 3D modeling system an AI can drive quickly and a person can art-direct precisely. A creator must be able to invent a model the catalog has never seen, change the shape of one component, turn it into an editable family, and deploy thousands of instances without writing thousands of instructions. Treat standalone asset creation as a first-class product. World building is a demanding consumer of the same tools.

Work in Wolvend/WebJS-Speedrun. Inspect the checkout and applicable instructions first. Preserve unrelated work. This is an implementation assignment. Run the software, inspect results, fix defects and deliver working increments with tests. Keep a short, resumable record of what actually shipped. Never present an interface sketch as a working API.

## Start with a proof that is hard to fake

Create a new articulated cargo handler in a blank project with no matching prefab and no model-specific engine code. Give it a chassis, cab with recessed windows, four wheel hubs, hinged boom, hydraulic cylinders, routed hose, gripper, paint slots and service panels. Use measured dimensions. Let a person drag the boom and see dependent parts follow. Expose the same operation to the AI.

1. Author one parametric definition from primitives and profiles. Save it, reload it, and derive a long-wheelbase version. Verify wheels, cab clearance and axle attachments.
2. Stamp 100 linked machines. Lock the paint of three and override one boom length. Repaint the family and change a shared bracket. Show exactly what inherited, what stayed local and which buffers changed.
3. Edit a single gripper by stable path. Check pivot limits, fit and contact. Undo and redo once. Reload and compare hashes and bounds.
4. Put machines on a working quay with a physical deck above the water. Check ground contact, clearance, access lanes and camera continuity. Change a dock without moving unrelated objects.
5. Repeat using a different family, such as an apartment block with an editable bay, or a curved pedestrian bridge following two anchors. No new engine code for that second family. A hardcoded hero demo fails.

### First acceptance gate from the planning review

Use a pure rebuild as the reference. Compose parent frame, parent socket, joint rotation and inverse child pivot in that order. With a fixed parent and angle, resizing a boom from 1 m to 2.5 m to a 0.7 m override leaves the hinge fixed and must reproduce a fresh 0.7 m build. Delete an overridden node in a draft and surface its ID. Coalesce repeated field edits. Save only source definitions and sparse overrides. History must not pin generated buffers. After undo or reload, compare resolved geometry and model data while allowing monotonic revision counters. Deliver revision 7 before a late 6, then skip a revision. The editor must reject stale results, request missing state and match the reference. Check GPU readback only in diagnostics.

## Architecture and migration

Begin with README.md, src/main.rs, compiler.rs, library.rs, variants.rs, mcp.rs, vision.rs and web/app.js. Trace one edit through validation, persistence, batch diff, picking, preview, history and export. Record current behavior and narrow integration points before changing formats. Reuse the existing catalog, procedural assemblies, editor, renderer and virtual scene boundary. Keep existing projects and the five MCP entry points compatible. Add a versioned reader and round-trip fixtures before writing a new format. Keep legacy stamps independent. Make linked instances explicit.

Rust owns recipe validation, model generation, constraints, measurements, stable IDs, spatial queries, revisions and cache invalidation. Chrome displays and manipulates the result. Share one source of geometry truth across high-quality rendering, picking, diagnostic previews and export. Document approximations in cheaper previews. Keep offline use and the existing low-memory path.

Represent a definition as bounded, typed data. Each node has a stable semantic ID, operation, typed parameters, inputs, local frame, optional named anchors, materials, tags and detail range. Use meters, explicit axes, rotation conventions and deterministic rounding. Validate a directed acyclic dependency graph before expansion. Record definition version, family seed, instance overrides, locks and provenance. A repeated element needs an identity independent of list order. When a part disappears, report affected overrides before applying a destructive edit.

Separate shape, layout, material and wear seeds. Derive random streams from stable paths. Changing paint must preserve transforms, silhouettes and placements. Cache geometry separately from material and instance transforms. Track reverse dependencies. A local edit invalidates the changed branch, dependent attachments, bounds and touched chunks only. Prove this with counters and full-rebuild comparisons.

## Geometry and editable construction

Implement the core in this order, delivering a tested path through preview, commit, reload and export at each stage.

1. Boxes, cylinders, tapered solids, wedges, profiles with holes, extrusion, local frames, arrays, mirrors, repeat-to-fit and named material slots. Permit direct editing of existing catalog models through reversible overrides.
2. Named point, edge, face and socket anchors with orientation, dimensions, compatibility and clearance. Add align, snap, mate, offset, pivot, hinge, slide, limits, symmetry and deformation constraints. Resolve derived transforms deterministically. Reject unsatisfiable cycles with the involved IDs.
3. Indexed meshes with consistent winding, normals, hard edges, UVs and material groups. Add inset, bevel, curve sweep, loft, bend, taper, twist and panel subdivision. Test sharp corners, concavity, holes, zero-length segments and reversed paths. Add cables, pipes, routed supports and real openings.
4. Union, subtraction, intersection and deterministic fracture. Use robust geometry routines with bounded work and explicit failure on invalid input. Keep editable source operands. Validate nondegenerate triangles and manifoldness where closed solids are promised. Support volumetric detail locally for caves or castings without voxelizing the entire scene.
5. Let the AI compose these operations into reusable generators using bounded arithmetic, clamped inputs, deterministic choices and finite repetition. Provide parameter ranges, units, defaults, attachment contracts, searchable tags, thumbnail, sample inputs and cost estimates. Save, fork, compare, pin and migrate generators. No host-language code generation or execution.

## AI control and editor UX

Expose the following capabilities through the existing typed interfaces. These are proposed operations. Check supported names before issuing a call.

- maker_catalog discovers models, parts, sockets, recipes and compatible alternatives by function, shape, scale and synonyms. Return a small ranked shortlist and optional contact sheet.
- maker_inspect reports parameters, stable paths, transformed frames, overrides, constraints, dependencies, defects and estimated cost. Support scoped spatial queries and pagination.
- maker_edit implements create, derive, mutate, attach, detach, fracture, bevel, optimize, repair, promote detail, generate family, save recipe, stamp and selective regeneration. Support single parts, instances, selections, families and bounded regions. Allow only typed selectors. Show match counts, changes, preserved locks and costs in dry runs.
- maker_preview returns a framed view of the changed area with optional silhouette, depth, object IDs, clearance or normal overlays. Return short structured diagnostics first. Reuse a prior image only when revision, target, pose, detail and lighting match. Avoid token-heavy full scene dumps and base64 in text.
- maker_history provides atomic undo and redo for the entire accepted command. Reject stale revisions. Never silently replay a committed edit after a preview failure.

Use a compact inspector with breadcrumb navigation from family to part, parameter sliders with numerical entry, local/world gizmos, socket overlays, isolation, lock controls, before/after, cost meter and one-click revert. Clearly distinguish edit definition, edit instance and make independent. Coalesce dragging into one undo entry. Cancel stale work. Ensure keyboard and pointer workflows agree. No inert controls.

## Quality under a budget

Support L0 composition proxy, L1 distant silhouette, L2 interactive, L3 close-up, L4 hero/export. Let the user lock quality per object, part, family, selection or camera. Preserve silhouette, joints, openings, contact and identifiers as detail changes. Prefer screen-space error with hysteresis. Lock quality over a camera shot to prevent popping. Make shadows, reflections, surface wear, ambient occlusion and expensive geometry optional independently. Add a low-memory preset with hard limits, visible estimates and explicit fallback reporting. Never lower a locked setting silently.

Share prototypes and materials. Batch by geometry and material, cull spatially, send deltas and keep GPU buffers stable. Use background jobs for expensive topology work, discard obsolete generations and bound cache memory. Measure before adding parallelism, SIMD, BVHs, compression, GPU work or dependencies. Avoid a draw call per screw. Bake detail only when it survives the target camera.

## Worlds built from models

Offer a single compact world recipe plus local editing down to a door hinge. Build land, drainage, roads, lots, buildings, interiors, utilities and props in dependency order. Place features from measurable constraints. Require sidewalks and street access, parking aisles, practical light positions, clear doors, coherent facades, believable service areas and natural green spaces. Keep individual structures editable.

Use connected drainage, slope, exposure, moisture, bedrock and sediment to guide ecosystems and erosion. Fit cliffs to exposed rock, trace debris downhill, and leave unsuitable ground empty. Maintain coast and water elevations across chunks. Replace mirrored scenery progressively with deterministic neighboring chunks sharing boundaries, links and seed conventions. Distinguish editable, streamed and background data. Regenerating one chunk must preserve locks and neighboring seams.

## Isolation and reliability

Keep virtual MCP confined to scene data. Accept only versioned, allowlisted operations. Forbid shell commands, arbitrary programs, paths, remote URLs, arbitrary shader code, plugins, account access and ambient host capabilities. Keep trusted local export separate. Validate finite values, transforms, recursion depth, dependency count, expanded instance count, output triangles, allocated bytes and execution budgets before mutation. Check cancellation during expansion. Test invalid references, oversized recipes, malformed graphs and stale edits against disposable projects. Failure must leave the prior revision intact.

## Measurement and delivery

Record git revision, hardware, OS, build flags, browser, viewport and quality. Compare identical seeds, cameras and output quality. Measure cold and warm paths separately with repeated samples and p50/p95. Split geometry time, serialization, IPC, upload, first visible frame and final-quality frame. Report peak RAM, estimated GPU bytes, triangles, draw calls, dirty batches, cache hit rate, payload bytes and tool calls. Use a named tokenizer if reporting tokens. Compare against explicit part instructions producing equivalent geometry.

Stretch targets for warm local operations are under 1 ms for a simple model, 15 ms for a detailed building, 100 ms for 100 variations, 10 ms for a localized edit and 50 ms for a thumbnail. Measure whether 90–99% fewer input tokens are achievable. Report misses honestly. The existing million-lot lab represents implicit records. Benchmark actual edited objects separately and report resident, generated, visible and drawn counts.

Run cargo test --locked, a release build, the existing MCP, editor, cheap and generator smoke suites, plus new tests for stable inheritance, geometry correctness, attachments, budgets, incremental equivalence and export. Verify GLB output with an independent validator and a second viewer. Inspect consistent front, side, top, close-up and three-quarter renders. Capture the worst failure, repair it and rerun. Save representative recipes, screenshots, commands, benchmark data and a concise list of unsupported operations. Update documentation and agent examples using only working commands.

## Collaboration

Use Duet to consolidate decisions, Sonnet 5.6 as driver and bounded Haiku 5.5 workers only where the requested account route is verified. Respect the user's cost-routing rules. No paid fallback, duplicate candidate swarms or automatic retries. Give workers narrow file ownership and one acceptance test each. The driver integrates, tests and fixes failures. Send only the relevant contract and change since the last checkpoint. Keep this comprehensive brief local. For routine turns use the short handoff and one task packet.
