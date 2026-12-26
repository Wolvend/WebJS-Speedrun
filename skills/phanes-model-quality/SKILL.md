---
name: phanes-model-quality
description: Improve Phanes Speedrun procedural model geometry, architectural silhouettes, modular connections, props and visual realism while measuring part budgets. Use when models look blocky, repeated, floating or stylistically interchangeable.
---

# Improve a Phanes model

Choose one visible defect and one repeatable comparison. Record the source family, seed, dimensions, yaw, camera and part count. Keep unrelated parameters fixed. If the request is broad, begin with a representative hero model and one repeated background instance.

## Diagnose cheaply

Use maker_catalog and maker_inspect to find the definition and bounds. Inspect part=* for names before retrieving individual nodes. Compare front and side silhouettes, top footprint and an eye-level view. A color change alone cannot establish a new geometry family.

For an authorized local editor, run the included read-only audit with Python 3 from this skill directory.

```text
python scripts/audit.py http://127.0.0.1:PORT
python scripts/audit.py http://127.0.0.1:PORT --piece roof --budget 24
```

It requests only the local module catalog and preview sheets. It compares normalized part geometry with colors removed, counts the most expensive default variant and reports identical groups. Shared geometry can be intentional. A different fingerprint can still be visually indistinguishable. Inspect thumbnails before claiming success.

## Select the right layer

- src/kit.rs controls modular style patterns. Preserve 4 m by 3.2 m mating planes. src/forge.rs expands phrases into editable nodes. Use rows, pairs, rings and beams to avoid repeated JSON. A repeated definition saves storage but still costs visible instances.
- src/elevation.rs, src/corner.rs and src/rounded.rs handle openings and corner pieces. Check both returns and the tip, glazing thickness, rail continuity and door approach. src/bend.rs and src/scheme.rs handle tapered rooms. Check both turn directions.
- src/domestic.rs and src/hall.rs place accessories. Anchor to a measured supporting surface. Reserve door swing, walking space and sight lines first. Test the whole footprint, including handles and foliage.
- Inspect src/builder.rs for current limits. Keep kit pieces within the tested 32-part target and expanded definitions within the 128-node engine cap. Reduce tiny trim before changing doors, floors, rails or stairs.

## Improve in order of visual impact

1. Fix proportion, support and negative space. Close unintended gaps. Use actual openings where a person should pass.
2. Make the construction legible at thumbnail size. Compare a stepped Deco parapet, a pitched timber truss, industrial sawtooth glazing and a recessed sci-fi service bay. Match regional references when supplied. Keep shared attachment planes fixed.
3. Add a limited secondary layer such as recesses, lintels, flashing, parapet caps or service hardware. Vary aligned stacks and repeated groups coherently.
4. Inspect near and far. Check clipping, floating pieces, z-fighting, shadow artifacts and route obstruction. Test a mirrored or rotated join and minimum and maximum parameters. Snapshot the same camera again.

Use tools/architecture-smoke.cjs on an empty editor for four matched façades. Use tools/forge-smoke.cjs for isolated shortcut models. Report before and after costs, visual evidence, remaining defects and which variants only change materials. When the problem is placement, seed behavior or learning, switch to phanes-procedural-intelligence.
