# 50 improvements for WebJS Speedrun Maker

The items below are proposed work. Each has a check that can tell us whether it helped. Start with the fixture ledger (1 and 31), the semantic socket path (11 and 12), and revision-bound evidence (41 and 42).

## Faster iteration

1. **Fixture ledger.** Check in tiny, typical, and 100,000-instance synthetic scenes. Compare the same operation and input at p50 and p95 on the same build and machine.
2. **Commit to visible frame.** Carry a commit ID through compilation and the viewport draw. Measure the time to the first stable frame with that ID.
3. **Editable ghost preview.** Show placements as temporary transforms and commit once on acceptance. Verify that scrubbing creates no history entries and cancel restores the frame.
4. **Batch preflight.** Report the first invalid operation with its index, affected object, and constraint. Verify that a failed mixed batch leaves the revision and all objects unchanged.
5. **Selection-first redirection.** Make edits target an explicit selection and summarize its size and bounds first. Test a repeated building row with one bay selected and verify only that bay changes.
6. **Reversible experiments.** Save a revision before a major change and provide a one-step rollback. Compare scene content and the hero frame before and after undo.
7. **Reusable diagnostics.** Provide plan, elevation, and walk-height camera presets from scene bounds. Test that they reveal buried entrances in a fixed fixture.
8. **Common edit recipes.** Support typed operations for straight runs, repeated bays, and aligned placement. Rebuild a street segment with fewer committed operations and compare geometry.
9. **Retain known-good intermediate states.** Promote a revision with a verified visual checkpoint before trying a larger variation. Track how quickly an agent can recover an approved composition.
10. **Repair the smallest region.** Return stale entity IDs on conflict when available. Test two unrelated edit sessions and count how often the agent can reuse the original proposed edit.

## Geometry and photographic quality

11. **Semantic sockets.** Declare attachment point, normal, and clearance for a door, pipe, or AC unit. Check fit by placing each across a varied wall fixture.
12. **Clearance volumes.** Give doors, stairs, and service panels volumes for how they are used. Catch a blocked fire door and an inaccessible condenser before accepting the edit.
13. **Construction footprints.** Give posts, beams, and slabs support metadata. Identify deliberately floating fixtures and disconnected columns in a structural test scene.
14. **Parameterized assemblies.** Parameterize floor counts, bay widths, and opening sizes with valid ranges. Test minimum and maximum settings against dimensions and required clearances.
15. **Silhouette gates.** Capture canonical masks for high-value assets. Compare front, side, and three-quarter silhouettes against approved references when changing meshes.
16. **Poly budgets by view.** Assign silhouette detail to hero props based on projected pixels. Verify that lower-detail variants keep silhouettes within a preview tolerance at the switch distance.
17. **Material swatch fixture.** Render a material library under overcast, practical interior, and night light. Check textures at correct scale and measure clipping and color shifts.
18. **Weathering from exposure.** Drive grime, rooting, and runoff by slope, drainage, and shelter. Compare adjacent covered and exposed bays in the same render.
19. **Motivated lighting audit.** Pair practical fixtures with light groups and inspect spill. Catch illuminated surfaces whose visible lighting has no plausible source.
20. **Camera continuity anchors.** Mark features that must read across the hero, reverse, and wide views. Measure projected area for each and check continuity of placement and light.

## Fewer tokens and cheaper inference

21. **Field projection.** Request only IDs, bounds, and tags when choosing assets. Measure response tokens and top-five retrieval recall on fixed search tasks.
22. **Stable selection IDs.** Reference named selections in consecutive edits. Compare full ID-list prompts with selection-based prompts and verify equivalent edits.
23. **Assembly instancing.** Send assembly ID, transform, and parameter overrides. Repeat the 200-object baseline and compare final scene state, request tokens, and elapsed time.
24. **Compact deltas.** Summarize changed IDs and aggregates since a revision. Measure tokens for a single-door fix on a large scene against a full scene read.
25. **One-shot retrieval ranking.** Rank assets locally on scale, material, function, and attachment compatibility. Benchmark useful assets in the top five before asking a model to rerank.
26. **Explicit detail levels.** Return a short result first with machine-readable expansion controls. Compare the total cost and success rate across selection, debugging, and framing tasks.
27. **Reusable brief record.** Store the approved scene constraints and camera IDs as structured local state. Check whether a returning model preserves the brief using fewer repeated tokens.
28. **Deterministic grammar choices.** Resolve ordinary variants with seeds and weighted constraints in Rust. Measure how many decisions can be reproduced without another model response.
29. **Choose local checks first.** Route bounds, intersections, and object counts to geometry queries. Compare answer accuracy and model calls on a mixed verification suite.
30. **Cost per verified result.** Record request and response tokens, paid calls, local compute time, and retries. Compare two workflows by completed, visually checked scenes per dollar.

## Rust and browser performance

31. **Incremental native compilation.** Report cold, warm, and one-edit times separately. Require hashes or equivalent outputs to match a full compile.
32. **Explicit dependency invalidation.** Track the batches dependent on a changed asset or entity. Compare edited outputs against a complete rebuild to catch stale batches.
33. **Shared geometry buffers.** Instantiate repeated assets with shared vertex data and per-instance transforms. Record GPU memory and draw calls in a large repeated facade scene.
34. **Spatial culling.** Index scene cells and skip cells outside the view. Verify frustum-edge objects stay visible while counting submitted instances on a scripted flythrough.
35. **Projected-size LOD.** Pick detail from on-screen size with hysteresis. Use a slow camera approach to measure transition flicker and frame time.
36. **Binary viewport transport.** Send large typed geometry arrays through a compact buffer with a small JSON header. Compare wire bytes, decode time, and geometry hashes against the current payload.
37. **Background browser decoding.** Decode large buffers off the main thread. Measure long tasks and time to first interaction when loading the largest fixture.
38. **Per-batch GPU updates.** Upload changed ranges only, with a fallback for full refresh. Measure upload size when nudging one object and check that edited and untouched batches draw correctly.
39. **Predictable memory ceiling.** Track allocations across repeated load, edit, and undo cycles. Fail the fixture if resident memory grows after objects are released and caches reach capacity.
40. **Prioritized scene loading.** Start with visible, likely-to-be-edited batches. Compare time to usable framing, input latency, and time to complete scene with identical outputs.

## Screenshot reading and tool trust

41. **Revision-bound previews.** Stamp each evidence frame with scene revision, camera, and viewport. Mark stale evidence after a relevant edit and test a forced mismatch.
42. **Crop-to-world grounding.** Return crop coordinates and object IDs mapped to the frame. Ask the model to resolve an ambiguous prop and verify it selects the correct object.
43. **One cheap overview.** Send a small image for framing and escalate to focused detail only when needed. Compare inference cost and the rate of caught defects against full-resolution input.
44. **Normalized before-and-after.** Fix camera, exposure, and crop so images differ only where edits affect the frame. Measure false visual changes on a no-op and locate a real moved object.
45. **Image ID pass.** Provide a compact object-ID overlay or picking map. Compare model selection accuracy for adjacent similar assets with and without it.
46. **Evidence packs by question.** Pair a single image with geometry facts relevant to the decision. Test an occluded door using its crop plus width and collision facts, and count unnecessary extra calls.
47. **Viewport visibility checks.** Compute projected bounds and occlusion for protected subjects. Verify that a hero object blocked by a column triggers a useful check.
48. **Visual defect fixtures.** Seed swapped materials, floating trim, repeated window patterns, and light leaks. Track detection precision, recall, and image tokens for each model route.
49. **Boundary regression gates.** Verify that native tools reject unexpected argument types, scene switches, raw endpoints, and unsupported operations. Confirm revision and content remain unchanged.
50. **Decision replay.** Record the scene revision, evidence IDs, selected asset ID, and committed operation after an agent change. Replay a sample from fixed fixtures and verify the resulting scene and the original decision inputs.
