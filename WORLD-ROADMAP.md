# Speedrun · 100 ways to improve procedural worlds

These are proposals. Numbers indicate suggested order within each section. Start with 1, 11, 21, 31 and 91.

## AI control
1. Let the agent specify a world as a hierarchy of regions, districts, lots and assets.
2. Give each region an independent seed so a nearby edit never rerolls the whole city.
3. Lock approved silhouettes, roads and camera views before regenerating a neighborhood.
4. Add placement rules for slope, moisture, sun, access and distance to neighbors.
5. Retrieve compatible generator recipes by intent and measured cost.
6. Allow a capped number of automatic repair passes on a failed constraint.
7. Return the smallest operation that reproduces a defect.
8. Let artists paint areas where changes are forbidden.
9. Rank alternate seeds against reference silhouettes locally.
10. Diff two world recipes in plain language before applying changes.

## Landform and deformation
11. Stitch neighboring height tiles using common border samples and normals.
12. Derive streams from drainage area and elevation.
13. Cut roads into hills with maximum grade and bend limits.
14. Build retaining walls where a foundation meets a steep cut.
15. Sculpt editable riverbanks along splines.
16. Support erosion brushes that conserve material.
17. Bend pipes, railings and cables along shared paths.
18. Taper towers and trunks with height-dependent cross sections.
19. Deform rock meshes with low-frequency displacement before adding fine surface noise.
20. Add overhangs and caves with local volumetric patches.

## Cities that grew over time
21. Grow streets from ports, stations, crossings and existing paths.
22. Subdivide irregular blocks into parcels with guaranteed street frontage.
23. Reserve civic squares and parks before filling parcels.
24. Increase building height near transit stops while protecting sightlines.
25. Simulate phases of construction so old districts survive among modern towers.
26. Set shopfront frequency from pedestrian access.
27. Generate loading docks on the service side of large buildings.
28. Connect utilities to occupied buildings along road corridors.
29. Grade-separate freight routes, footpaths and fast transit.
30. Guarantee every occupied district has an accessible exit.

## Architectural quality
31. Build façades from floor plans so openings align with rooms.
32. Generate watertight pitched roofs from building footprints.
33. Introduce cornices and recessed joints from reusable profile curves.
34. Generate curved corners and chamfered shop entrances.
35. Fit fire escapes to accessible doors and landing heights.
36. Align wet rooms vertically and connect visible plumbing.
37. Vary window reveals by climate and architectural era.
38. Use room impostors behind distant windows.
39. Generate mechanical penthouses sized to their buildings.
40. Add signs of repair where buildings meet later extensions.

## Nature
41. Simulate competition for canopy light with a neighborhood occupancy grid.
42. Generate branching trees using species-specific growth curves.
43. Vary root exposure with local terrain slope.
44. Distribute saplings near parent trees and fallen logs.
45. Align grasses and moss with prevailing wind and moisture.
46. Leave natural gaps around trails and stream channels.
47. Build rock outcrops along geological strata.
48. Expose climate and season as shared controls across assets.
49. Add tree-line transitions through elevation bands.
50. Model disturbance history such as logging, fire and regrowth.

## The model library
51. Give every model real measurement ranges and a documented pivot.
52. Add typed sockets for pipes, beams, power feeds and doors.
53. Define material slots independently of mesh shape.
54. Store front, side, silhouette and scale-reference previews.
55. Generate physical collision proxies separately from render meshes.
56. Verify every asset in an independent glTF viewer.
57. Detect close duplicates using silhouettes from multiple views.
58. Record license and source provenance for imported assets.
59. Add a reusable skeletal rig for human poses.
60. Preserve editable construction history when promoting an assembly to a model.

## Rendering
61. Bake contact shading into vertex colors on static geometry.
62. Capture low-resolution reflection probes per neighborhood.
63. Stream shared trim textures on demand.
64. Generate grime below ledges using actual runoff paths.
65. Use clustered lights for dense night scenes.
66. Fade small geometry smoothly at detail boundaries.
67. Stabilize thin lines with coverage-aware filtering.
68. Add world-scale atmospheric scattering with a cheap lookup texture.
69. Draw distant trees and towers as view-dependent impostors.
70. Give shadows a strict per-frame update budget.

## Speed and memory
71. Stream only tiles around active cameras.
72. Represent untouched tiles by seed and edits alone.
73. Pack transforms into quantized chunk-relative buffers.
74. Reuse geometry allocations after objects are deleted.
75. Rebuild dependencies only when their parameters change.
76. Schedule background compilation from camera velocity.
77. Cull occluded blocks behind large opaque buildings.
78. Make the detail target respond to measured frame time.
79. Pin a configurable memory ceiling and evict cold tiles.
80. Compare serial and parallel paths before spawning workers for a small change.

## Vision and animation
81. Return a change mask alongside the AI preview.
82. Request detail crops by object ID and camera angle.
83. Export stable per-object ID masks across an animation.
84. Export motion vectors for camera and object movement.
85. Include surface normals and material IDs with depth.
86. Detect camera paths that cross walls or terrain.
87. Lock detail transitions during final guide capture.
88. Report temporal shimmer as a numeric error across a fixed camera move.
89. Preserve color management metadata throughout the render pipeline.
90. Match a reference camera using vanishing points and known dimensions.

## Proof and reliability
91. Add a gate for unsupported geometry, floating objects and intersections.
92. Check that doors, paths and bridges are traversable.
93. Compare visibility by exact sorted IDs on benchmark runs.
94. Run repeatable benchmarks on actual integrated graphics.
95. Track CPU memory, GPU allocations and browser heap separately.
96. Measure how many AI tokens produce an accepted edit.
97. Compare output images at matched camera, lighting and quality.
98. Run long edit and undo sequences to detect memory leaks.
99. Record procedural version, seed and hardware with every benchmark.
100. Publish reproducible, quality-matched tests against alternative engines.