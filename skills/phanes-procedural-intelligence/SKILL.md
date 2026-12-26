---
name: phanes-procedural-intelligence
description: Design and test Phanes Speedrun generators, seeded model families, spatial constraints, prompt-to-recipe translation and local preference learning across eras, building sizes, interiors, streets and landscapes.
---

# Procedural intelligence for Phanes

Separate what the user fixed, what geometry requires and what may vary. Preserve the user's named constraints across proposals. Treat the language model as a planner, Rust as the geometry and validation engine, and local feedback as a ranking signal. Identify unimplemented capabilities before describing results.

## Translate a brief

Extract subject, era, use, spatial relations, dimensions, density, wear, seed, cost and camera distance. Resolve meaningful conflicts before generation. Leave unspecified attributes variable when safe. Save the normalized brief alongside the candidate seed for reproducibility. Only send fields accepted by the current operation. The engine accepts constrained phrases. Translate arbitrary language into those phrases outside the parser.

Example brief: a cramped medieval passage opening onto a busy market. Reserve a traversable centre line. Generate two facing runs of shops and arches with opposing yaw, a wider landing at the market, then stalls and props outside the walking lane. Place the camera at human height looking through the arch. For a quarantined sci-fi version preserve the route and dimensions, exchange the massing, openings, material logic and functional objects. Verify what the live catalog provides. Build missing pieces via forge or a new generator.

## Design generators

- Use an explicit support graph. A window needs a wall span, a balcony needs access and support, a sink needs a counter, and a roadside object needs a curb segment outside a crossing. Generate hosts before dependents. Preserve stable local attachment coordinates.
- Fit categories to usable dimensions. Subtract circulation, setbacks, core and unusable margins before selecting a count. Cap by feasible capacity, requested density and remaining part budget. If a candidate fails, try a smaller compatible family or omit optional detail. Report missing required elements.
- Keep global rules, district style, building form, room use and individual variation at separate scales. Derive deterministic random choices from master seed, stable entity identity and purpose. Avoid one shared sequential random stream. Changing a curtain should not move a street.
- Give wildcards a whitelist, weights, exclusions and explicit overrides. Apply style at the level where it makes sense. Share a structural family along a block, then vary signs and occupancy independently. Do not randomize every window.
- Sample cheap candidates first. Reject overlap, unsupported objects, inaccessible entrances and invalid slopes. Rank survivors for fit, visual variety, brief match and cost. Preserve one unranked baseline. Reuse definitions for repeated geometry. Bound retries and return a concrete reason if nothing fits.

## Use existing learning correctly

Read src/rank.rs and the current maker_inspect help before using feedback. Project preferences are separate for world choices, towers, furnished rooms and prop density. Record only the user's explicit choice between known alternatives. Never convert the agent's own judgment or test fixtures into user votes.

| Operation | Feedback identity |
| --- | --- |
| prefer | seed and winning and losing candidate indices from the same batch |
| prefer_tower | architectural batch seed and indices |
| prefer_rooms | actual winning and losing room seeds |
| prefer_props | winning and losing density and the compared room area in m² |

Scheme preview exposes front_props and rear_props. Explicit prop_density wins. The local density ranker starts at 0.55 and scores discrete levels by area. The feedback system does not train meshes or learn arbitrary model types. If implementing model choice learning, define measurable features such as aspect, opening fraction, support style and detail cost. Filter invalid candidates before scoring. Keep a versioned fallback for projects with no votes.

## Prove improvement

Use a disposable project for synthetic votes. Confirm zero-vote behavior, a changed ranking after a known preference, transfer to held-out seeds and sizes, persistence, reset and manual overrides. For generation compare the same seed at low and high density, a different seed, a small and large footprint, and a rotated case. Test required relationships numerically and visually. Include rejected placements and budget reductions in the report. For geometry-specific checks use phanes-model-quality. For edit and preview tools use phanes-speedrun.
