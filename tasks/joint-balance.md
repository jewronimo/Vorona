# joint-balance — CORE research

Base: 1bf1b26; branch task/joint-balance. Owner request 2026-12-04.

- Audit 14 layer-production acceptance cases: unique shared-edge angle imbalance (ring/slanted), back/front polygon areas by complete triangles and hexagons.
- Exact bisectors everywhere: cylinder relief .25; cone/flare/vase smooth, constant rows. Measure native SAT and corner void width/depth.
- Pair-plane: one pair continues per non-rim four-way corner, no edge twice; existing C4 objective augmented by balance, cap .3 inch front movement.
- No production routing change, merge, publication, schedule or official dev-check by this agent.

## Agent notes

Applied vorona-rust-container skill. All Rust runs in Vorona-dev. Parent owns official checks. Finite directional corner-gap maxima are explicitly lower bounds, not a continuous certificate of the .015-inch void limit. Preserve failed rebuild evidence and do not publish unverified candidates.


## Results / remaining constraint limitations

See `docs/joint-balance-research.md` for all 14 baseline rows, four bisector cases,
four paired C4/solid cases, exact commands and gate decisions. No candidate passes.
The paired research implementation enforces at-most-once edge continuation and
hard .3-inch front motion; it does NOT achieve the stronger condition that edges
continued at their opposite endpoint remain exact bisectors here. Those balance
residuals remain nonzero. Assignment mirror symmetry is not certified. This is
failed research evidence, not a completed owner-review construction or feasibility
proof. No request/schema changes, production-routing changes or official checks.
Targeted audit 3/3, pair construction 1/1, production-routing 1/1 and focused
clippy pass. Initial indexing panics preserved under logs/failed-initial and fixed.
