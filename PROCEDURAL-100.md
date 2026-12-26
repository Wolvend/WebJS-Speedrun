# Phanes Speedrun • 100 proposed procedural tools

## First five builds

| Priority | Tool | Acceptance test |
| --- | --- | --- |
| 1 | 3 • Floor lofts | A rectangular podium transitions into an elliptical crown without gaps. |
| 2 | 72 • Independent seeds | Rerolling plants leaves every wall transform unchanged. |
| 3 | 85 • Repetition detector | Find repeated elevations across rotations without flagging identical structural columns. |
| 4 | 23 • Continuous cores | Each landing remains aligned through a 90° twist. |
| 5 | 91 • Cost estimate | Warn before a recipe crosses the part limit and offer a cheaper preview. |

These are proposed additions to the Rust generator and virtual MCP. Keep recipes deterministic, measure edit time and peak memory, and compare identical camera angles before accepting visual changes.

## Shape and silhouette

1. Fit building footprints to irregular parcels while preserving street frontage.
2. Sweep variable cross-sections along editable splines for roofs, arcades and bridges.
3. Loft between different floor outlines to taper, split or merge towers.
4. Cut atriums and light wells through multiple floors with one operation.
5. Generate occupied skybridges between aligned landings.
6. Branch a tower above a shared podium with clearance checks.
7. Vary cantilever depth within an editable support envelope.
8. Fit vaulted roofs and clerestories to arbitrary spans.
9. Carve hillside buildings into terrain with stepped retaining walls.
10. Reject near-duplicate silhouettes across a block using tiny occupancy images.

## Facade design

11. Divide elevations into a base, middle and crown with distinct construction rules.
12. Wrap facade bays around corners without leftover slivers.
13. Place mullions on room partitions so they stay out of doorways.
14. Generate operable louvers from sun direction and privacy requirements.
15. Recess glazing by material thickness and add sill shadows.
16. Vary balcony depth according to the room behind it.
17. Distribute facade repairs by building age and maintenance history.
18. Route downpipes from roof drains to ground outlets.
19. Place HVAC units where service access and airflow allow.
20. Create storefront awnings, shutters and signs within measured frontage.

## Interiors and circulation

21. Solve room adjacency from a brief and minimum dimensions.
22. Pack rooms along curved walls using radial partitions.
23. Reserve a continuous vertical core before twisting floors.
24. Route switchback stairs with headroom and landing checks.
25. Align elevator doors with unobstructed circulation paths.
26. Stack kitchens and bathrooms around shared plumbing shafts.
27. Score daylight at work surfaces and move desks accordingly.
28. Check door swings against furniture and neighboring doors.
29. Walk every room to a street entrance with a virtual pedestrian.
30. Expose a live section cut with room labels and blocked routes.

## Urban form

31. Grow streets outward from historic centers in construction phases.
32. Subdivide blocks using target frontage and lot depth distributions.
33. Spread density along transit corridors with gradual falloff.
34. Convert a population target into dwelling counts and building heights.
35. Protect sightlines to selected landmarks during infill.
36. Generate mixed-use corners based on pedestrian traffic.
37. Reserve courtyards by sunlight hours and neighboring window exposure.
38. Simulate parcel mergers and extensions as a neighborhood ages.
39. Place pocket parks where walking access to green space is poor.
40. Balance building height against street width for a chosen enclosure ratio.

## Roads and infrastructure

41. Construct junction surfaces from lane boundaries before painting lines.
42. Trace legal turning paths to size curbs and traffic islands.
43. End lane stripes at computed stop lines and crosswalks.
44. Adapt sidewalk ramps to actual curb heights and crossings.
45. Route service alleys to loading doors with turning clearance.
46. Fit parking stalls around islands, entrances and pedestrian paths.
47. Choose bridges or tunnels from grade and earthwork costs.
48. Space streetlights by estimated pools of light and tree obstruction.
49. Match quay elevations to tidal range and ramp length.
50. Connect roofs, gutters, storm drains and outfalls into catchments.

## Terrain and ecology

51. Trace drainage basins before placing rivers or settlements.
52. Cut narrow bedrock gorges and widen alluvial valleys downstream.
53. Orient cliff fractures along regional rock strata.
54. Place talus below plausible source cliffs by slope and rock size.
55. Accumulate snow by exposure, wind shelter and incline.
56. Grow vegetation from moisture, light and soil depth maps.
57. Cluster seedlings around parent trees with competition for canopy space.
58. Shape tree crowns around walls, wires and neighboring branches.
59. Vary exposed roots and soil washout along heavily used trails.
60. Regenerate only affected downstream channels after a terrain edit.

## Materials and lived-in detail

61. Infer wear from pedestrian and vehicle paths.
62. Streak walls below real joints, leaks and overflow points.
63. Collect grime in sheltered recesses using cached exposure samples.
64. Age paint according to sun direction and material type.
65. Align masonry courses across corners and openings.
66. Assign construction-era palettes across neighboring parcels.
67. Place curtains and lights using household schedules.
68. Fit cables between anchors with adjustable sag and clearance.
69. Place clutter using support surfaces, reach and free space.
70. Generate consistent fictional businesses across signs, windows and interiors.

## AI control

71. Let a single instruction lock shape while rerolling details.
72. Give every property its own seed so unrelated choices survive edits.
73. Select objects by relationships such as balconies overlooking water.
74. Return a compact explanation of which rules produced a selected feature.
75. Preview three materially different solutions within a fixed part budget.
76. Infer a reusable recipe from an edited example.
77. Apply a local exception without breaking future procedural regeneration.
78. Show the smallest conflicting set of constraints when generation fails.
79. Translate a reference silhouette into editable floor profiles.
80. Save a named architectural vocabulary shared across projects.

## Cheap visual inspection

81. Send the AI cropped before-and-after thumbnails of changed regions only.
82. Render object IDs so a pixel can identify the responsible rule.
83. Summarize visible materials and coverage before requesting a screenshot.
84. Rank camera angles by how much unseen geometry they reveal.
85. Detect repeated neighboring floors using facade fingerprints.
86. Flag floating props from sampled support distances.
87. Find intersecting rails and walls with a spatial index.
88. Score silhouettes at the intended delivery resolution.
89. Compare motion passes for flicker, popping and unstable detail.
90. Export synchronized depth, normal and object masks for video guidance.

## Runtime and budgets

91. Predict part count and memory before expanding a recipe.
92. Share identical model definitions across separate building commands.
93. Cache geometry by parameters and invalidate only edited dependencies.
94. Stream distant districts as nested groups with stable IDs.
95. Replace distant interiors with baked window cards.
96. Allocate detail by projected pixel coverage and camera speed.
97. Preload visible geometry along a planned camera path.
98. Pack repeated transforms into quantized chunk-local coordinates.
99. Benchmark edit latency and peak memory on fixed low-end presets.
100. Automatically simplify the least visible features when a frame exceeds budget.