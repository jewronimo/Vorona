# A08 — owner-requested zero-gap concurrent corner joints

Owner correction relayed 2026-11-25 supersedes the earlier point-spread gate.
Requested joint gap is zero. Preserve constant 0.375-inch normal stone thickness,
all outer geometry byte for byte, and the hard 60-degree bevel cap (partials too).
A05 and production acceptance remain unchanged.

## Correct closure and collision metrics

For each interior shared outer corner, fit the common joint-plane corner line
through that frozen corner using the smallest-eigenvalue direction of the sum
of incident unit-side-normal outer products. Report every owner piece/corner,
line direction, maximum perpendicular inner-corner distance (<=0.001 inch),
and maximum incident side-plane distance at projected inner-corner positions
(<=1e-6 inch). Along-line inner depths and pairwise spread are informational;
different inner points on the same line do NOT fail closure. A line with excess
side-plane residual is not certified as common, even if inner distances pass.

Convex penetration is minimum separating translation over BOTH solids' face
normals and EVERY cross product of actual polyhedron edge directions (outer,
inner, and connecting). Normalize axes; use endpoint displacement, including
containment, not merely overlap length. Check all bbox pairs within 0.1 inch.
Hard limit <=0.001 inch. Retain the old inscribed-sphere diameter only as a
cross-check, never the collision gate. Invalid convex solids fail explicitly.

## Retraction of earlier infeasibility claim

The prior inward-plane dual certificate bounds pairwise point diameter, NOT
perpendicular distance to a common line. It therefore proves nothing about the
corrected requirement. It remains informational historical data only. There is
NO mathematical no-solution certificate for corrected A08 in this worktree.

## Corrected cylinder research result — NOT PASSING

Native solver now removes equal along-line depth residuals and concurrently
optimizes the shared-edge rotations and two direction unknowns per corner.
The fixed 120-sweep attempt does not converge to the required tolerances:

| Metric | Immutable baseline | Rejected candidate |
| --- | ---: | ---: |
| Nearby pairs | 2148 | 2148 |
| SAT penetration failures | 252 | 352 |
| Maximum SAT penetration, inch | 0.063536254734 | 0.045520378063 |
| Sphere cross-check failures | 252 | 348 |
| Closure failures | 528 | 528 |
| Maximum perpendicular distance, inch | 0.074153957524 | 0.046693720072 |
| Side-plane line failures | 528 | 528 |
| Maximum side-plane line residual, inch | 0.038514776794 | 0.025899200547 |
| Maximum bevel, degrees | 11.649398377933 | 44.126190247674 |
| Bevel/convex failures | 0/0 | 0/0 |

Residual L2 0.5567929445023175. Worst candidate closure corner:
(2.3701782682577406,16.3168921903796,-8.845625720133519), owners
A000081[1], A000082[4], A000368[2], A000391[0]. Inner-corner distances
are too large because the incident candidate side planes do not share a line:
local side-plane line residual 0.025587564903217216 inch. Along-line depths
[0.39133180958801694,0.3922543513088159,0.42225137773743315,
0.3723406959871411] are informational, not failures themselves.

Candidate is atomically rejected; exported pieces remain baseline. This is a
failed bounded numerical attempt, not proof no solution exists. Stop here:
no A06 extension or production integration on a failed cylinder; A07 source is
absent on main and explicitly skipped. Do not relax thickness, cap, or outer
geometry. C2 is untouched; its 15-test feasibility integration suite passes (corrected-c2.log).

## Evidence

`runs/logs/corner-joints/corrected-baseline-audit.json`,
`corrected-candidate-cylinder.json` (report.candidate_audit is rejected geometry;
top-level pieces/audit are unchanged baseline), `corrected-summary.json`,
`corrected-build.log`, `corrected-targeted.log`. Every failed corner and pair is
retained with identifiers/coordinates. Four targeted regressions and focused
warnings-denied clippy pass, including along-line separation acceptance and SAT
containment/touch/separation. Rust ran only in Vorona-dev.

No official dev-check, acceptance, publication, commit, push, or scheduling.
Production integration and full acceptance remain incomplete and parent-owned.


## Sparse global LM cylinder result — PASSING native research candidate

Supersedes the failed bounded coordinate-sweep conclusion above. No mathematical
infeasibility was established or needed. Replaced coordinate descent with global
Levenberg–Marquardt, sparse local Jacobian rows and deterministic diagonally
preconditioned conjugate gradients. Each joint incidence couples its shared
rotation to its corner direction. Constant thickness is imposed by rebuilding
against each unchanged parallel inner plane; no equal-along-line-depth objective.
No new dependencies. Fixed budgets: 400 LM iterations, 800 CG iterations per LM
step. The existing 1e-5 angle preference remains (so total residual is not a
geometric tolerance); the independent native audit determines acceptance.

552-piece cylinder candidate passes: 2148 nearby pairs checked, zero SAT,
closure, side-plane-line, bevel, convexity, or sphere-cross-check failures.
Maximum perpendicular corner distance 1.3951233350406682e-7 inch; maximum
side-plane-line residual 7.563713199515432e-8 inch; maximum bevel
59.63092262437539 degrees. Outer arrays remain byte-identical; all other
non-inner/non-edge piece fields remain identical; measured normal thickness
error <=9.103828801926284e-15 inch. Total objective L2
0.00017546784848669367 includes regularization. Informational along-line point
spread reaches 0.39280910609662845 inch and is NOT a closure failure.

Evidence: `runs/logs/corner-joints/global-lm-cylinder.json` contains the accepted
pieces and complete audit; `global-lm-summary.json` contains condensed metrics;
`global-lm.log` preserves build/convergence output. `global-lm-targeted.log`:
five targeted tests pass (including new frozen-ring/thickness solver regression)
and focused clippy with warnings denied passes. Rust ran only in Vorona-dev.
Original baseline and all prior rejected-candidate artifacts are preserved.
This is NOT official dev-check/acceptance or production integration. A06 extension,
A07 skip, full checks, owner STEP visual gate and publication remain parent-owned.

Independent full cylinder repeat is byte-identical (SHA-256 `3b85969be053d4c53156e53bed55eb8007a0ee9e95d0357afe840ff68a7c13e3`);
repeat artifacts: `global-lm-cylinder-repeat.json`, `global-lm-repeat.log`.

## Production integration and targeted A06 continuation

The production `rectified_assembly::solve_assembly_reporting` now corrects the
selected outer assembly once, after phase selection and smooth-twin checks.
All outer faces/planes/provenance remain frozen. Rebuild imposes the unchanged
parallel inner plane at requested thickness. Failed candidates are atomic and
append A08 solid errors; the existing A06 report, production validation and full
`make acceptance` native/numbered stages therefore cannot silently pass them.
Diagnostic native assembly JSON carries `corner_joints` plus piece `outer` and
`inner` arrays. No public CoreOutput schema change was made.
Back-gap distances/violations are recomputed on the corrected pieces.

Added inner-edge feasibility residuals (including clipped partials) to prevent
collapsed offsets during LM. The objective aims at 59.999 degrees, strictly
inside the unchanged hard 60-degree audit cap; this fixes cone cases whose
previous values exceeded 60 by sub-microdegree amounts. No gate was relaxed.
The bounded 400-LM/800-CG budgets and 1e-5 angle preference remain unchanged.
A 1e-7 angle-preference experiment did not resolve side-line failures and caused
a cone back-gap failure; it is rejected and reverted. Its raw logs remain in
`runs/logs/corner-joints/a06-low-bias/`.

Final-source required A06 native matrix: **8/14 pass, 6/14 fail, no timeouts**,
including byte-identical deterministic repeats, 90 seconds per case. Both
cylinder modes, both cone modes in both row policies, and symmetric vase in
both policies pass. Smooth vase (both policies) and flare (both modes and
policies) fail the <=1e-6 side-plane-line gate. Their candidates have zero SAT,
perpendicular closure, bevel or convexity failures; side-line residuals still
reach 2.905094041275036e-5 inch for constant smooth vase. Candidates remain
rejected; this is a bounded numerical failure, NOT an infeasibility proof.
These required failures block full acceptance/merge. No waiver applies.
Evidence: `runs/logs/corner-joints/a06-feasible/` contains all full JSON,
per-start raw reports, timings, deterministic repeats and `a06-summary.log`.
The earlier integrated matrix is preserved under `a06-integrated/`.

Final production cylinder (552 pieces, 2148 nearby pairs): max SAT penetration
4.3643219704847525e-8 inch; bevel range approximately 0 to
59.629750635648186 degrees; absolute bisector deviations 0.9398599496240158 to
57.13286307573323 degrees. Max perpendicular closure 1.395204663727952e-7 inch;
max side-plane-line residual 7.564083190012005e-8 inch. All corrected hard gates
pass. `production-cylinder-summary.json` records these values; full vertices
and detailed owner/corner/edge diagnostics are in
`a06-feasible/a06-cylinder-constant-symmetric-s1.json`.

Five targeted unit regressions and focused warnings-denied clippy pass:
`production-targeted-final.log`. Official dev-check/full acceptance, owner STEP
review, commit, push and publication were NOT performed. A07 explicitly skipped.

Integration test compilation initially caught the newly added native diagnostic
field missing from the validation fixture. Updated that initializer; all test
binaries now compile and the three validation integration tests pass, recorded
in `integration-test-build-final.log`. No official dev-check was run.


## Exact-constraint refinement continuation — all 14 required native cases pass

Supersedes the prior 8/14 numerical result. No tolerance or cap changed. The
regularized objective has a nonzero geometric optimum; increasing its iteration
count alone cannot remove that bias. Direction derivatives are now analytic,
including projection of rim tangent coordinates. After the existing 400-iteration
regularized basin selection, incidence residuals >=1e-7 trigger unbiased exact
constraint refinement with damping reset to 1e-8, at most 500 additional LM steps
(each still at most 800 deterministic CG iterations). Already accurate basins
are retained to avoid unnecessary null-space drift of physical back-gap margins.
The threshold is only a refinement trigger; the independent unchanged audit and
production gates still determine acceptance. No new dependency.

First experiment (refine every case at iteration 300) fixed all six side-line
failures but moved constant relief cone back-gap to 0.500040492489 inch, over the
unchanged 0.5-inch limit. Rejected experiment artifacts remain in
`runs/logs/corner-joints/a06-refinement/`. Final basin-retaining source passes
**14/14 required native cases**, all byte-identical deterministic repeats, no
timeouts. Worst repeat-inclusive time 61.721 seconds under the existing 90s budget.
All six former failures converge in 402–403 iterations. Maximum values across all
14: side-line 4.181884158405147e-8 inch, perpendicular 7.790125124498484e-8 inch,
SAT penetration 1.1609228245390568e-8 inch, bevel 59.999000001137745 degrees,
back-gap 0.4997177208545984 inch. Every outer vertex array and plane matches the
previous frozen-geometry artifact exactly; measured normal thickness error
<=1.2434497875801753e-14 inch. Zero hard audit failures; native acceptance and
repeat flags true in every case.

Evidence: `runs/logs/corner-joints/a06-refinement-final/` contains full JSON,
all per-start raw reports, timing, summary, and `refinement-summary.json` with
per-case frozen geometry/thickness verification. Five focused Rust regressions
and library warnings-denied clippy pass in `refinement-targeted.log`. Builds and
all Rust runs used Vorona-dev. Prior artifacts/source work are preserved.
Official dev-check/full acceptance, numbered stages, owner review, commit and
publication remain parent-owned; this native result is not manufacturing approval.


## Full acceptance failure diagnosis and focused repair

The preserved run `runs/logs/acceptance-20261125T204811Z-75129/` exits 1.
Its sole observed blocking numerical regression is ignored release test
`smooth_cylinder_square_joints_have_no_invalid_input_solids`
(`ignored-release.log:193`): 864 side-line failures, zero intersection,
perpendicular closure, bevel or convexity failures. Cargo stops that stage at
this failure, so later ignored test binaries are not certified by this run.
All fourteen required A06 native cases are accepted with identical repeats;
all fourteen numbered production/STEP cases pass with determinism true.
A05 has 94 passes, the explicitly accepted cylinder depth1.5/random0.5/seed3
timeout (incomplete, not passed), and report-only cylinder depth1/random0/seed1
timeout. Twelve report-only A06 random/doubled cases time out; none are waived
required cases. Owner STEP review remains separate and pending. A07 skipped.

The active short-inner-edge feasibility derivative used a forward angle probe
of 1e-6 radians. On clipped triangle pieces this crosses the hinge and biases
the derivative, stalling both LM stages. Reducing only this derivative probe
to 1e-8 radians resolves the existing regression with all hard gates unchanged.
Diagnostic experiment: max incidence residual drops from 3.196105841e-5 to
1.889750856e-11 inch and active edge penalty becomes zero; final candidate
passes the independent audit. Temporary diagnostics were removed.

Final focused verification only: five corner-joint library tests plus the
single existing ignored triangle regression pass in
`runs/logs/corner-joints/failure-diagnosis-final.log` (Rust in Vorona-dev).
Original reproduction and derivative experiment logs are retained alongside it.
No official checks, publication, commits or pushes were performed in this
repair; full acceptance must be rerun by the parent before claiming success.

## Owner Task E layer-plane decision — 2026-11-30

Owner explicitly supersedes frozen-front geometry for this experiment: horizontal
layer rings lie midway between physical surface seed-row heights **after phase**;
ring corners are the exact intersection of the two polygon planes and Y=m_k.
(The owner's z=m_k means height; the repository uses Y-up.) Each horizontal
layer plane is itself the shared joint plane. At each mid-layer four-piece
corner use the normalized sum of its four incident outward face normals, with
each incident shared joint containing both the outer edge and that direction.
Flat joints, sharp corners, no voids/overlaps; SAT and perpendicular closure
<=0.001 inch. Research setting `max_joint_bevel_deg` defaults to 30 degrees;
existing thickness, size, angle, relief/twin, symmetry and rim gates are not
waived. Scope: cylinder relief 0.25 and cone smooth only.

Implementation is an explicit research API (`rectified_planes::solve_layers`,
`rectified_assembly::assemble_layers`) and example `corner_joint_layers`;
production selection is deliberately unchanged while the measured closure gate
fails. No schema or production parameter was silently changed. Five-start/150
iteration deterministic C4 solve retains all existing C4 gates, symmetry copies,
clipping and native solid/size/angle/rim checks. Layer heights use *undepressed*
surface seeds, not depth-offset polygon points (important on cones). Mid-layer
corners retain their original two-plane-line parameterization. Selected baseline
phase is held fixed at 0, not searched again. Existing production twin checks
remain unchanged; the new research candidate has **not** passed a layer-mode
relief/smooth-twin check and is not production-qualified.

### Measured bounded results: REJECTED, not infeasible

| Native metric | Cylinder relief .25 | Cone smooth |
|---|---:|---:|
| Pieces | 552 | 360 |
| C4 configured gates | pass | pass |
| SAT maximum, inch | 0.0006550444172 | 1.065814104e-14 |
| SAT failures / invalid convex solids | 0 / 0 | 0 / 0 |
| Perpendicular closure maximum, inch | 0.08061658779 | 0.08701505298 |
| Closure failures / side-line failures | 360 / 360 | 224 / 224 |
| Side-plane-line residual maximum, inch | 0.06830981676 | 0.07233710099 |
| Layer bevel max / p95, degrees | 16.31234205 / 14.95416997 | 22.61311843 / 21.25904820 |
| Mid-layer bevel max / p95, degrees | 13.33709986 / 13.27018988 | 19.55212905 / 19.12681795 |
| Front movement max / median, inch | 0.2988179924 / 0.06076200188 | 0.01205279330 / 0.00456864834 |

These are real rejected candidate solids, not baseline solids relabeled as a
solution. Both assemblies have zero reported native violations/solid errors and
paired outer/rim closure, but the independent A08 *inner* corner-line gate fails.
Prescribing horizontal ring joints and the mid-corner mean-normal joints does
not automatically make all incident joint planes concurrent at ring corners in
these solved geometries. For example cone corner
[-5.032068555679784,56.29915335371909,-3.3303016199222637], owners
A000124[0], A000133[3], A000401[1], A000402[0], has perpendicular residual
0.08701505297568986 inch. Complete witnesses are retained in the full JSON.
This is evidence of failure of these bounded constructions, **not a proof that
no front-plane/slide solve can satisfy the owner's requirements**. Concurrent
ring constraints are not yet coupled into the C4 objective. No gates relaxed.

Front movement compares matching piece IDs and equal-length ordered outer
arrays against the saved pre-layer cylinder baseline and final-refinement cone
baseline. It counts incident occurrences, not unique corners: cylinder 2196,
cone 1440. Cylinder pieces whose clipped topology/cardinality changes are
excluded from that comparison, not asserted unmoved. No nearest-neighbor
substitution is hidden in the metric.

Evidence under `runs/render_tmp/`: `cyl_layers_full.json`,
`cone_layers_full.json`, full per-start `*_layers.log`, compact requested
`cyl_layers.json` (also cone), and `cyl_layers_REJECTED.step`,
`cone_layers_REJECTED.step`. STEPs are for review of explicitly failing
candidates only. Export evidence `*_layers_step_evidence.json`; no SolidWorks
visual approval claimed. Build logs `layers-build*.log`; focused verification
`layers-targeted.log`. Earlier artifacts/work remain intact. All Rust ran only
in Vorona-dev, started from its pre-existing exited state. No full acceptance,
commit, scheduling or publication performed.

Final-source focused checks: exact/singular layer intersection regression 1/1,
existing corner-joint regressions 5/5, all rectified-plane unit regressions
13/13 pass; library + new example warnings-denied clippy passes. `git diff
--check` passes. Final-source cylinder repeat has identical C4, assembly, full
audit and metric JSON subtrees (wall-clock seconds intentionally differ),
recorded in `layers-repeat-evidence.json`. Cone repeat was not run. These
focused checks do not certify the failing closure gate or full acceptance.

## Coupled-layer continuation — implementation repaired, not a passing solution

2026-11-30 continuation adds explicit signed ring-joint concurrence rows to C4,
with a matching sparse dependency graph. Horizontal traces are normalized so
near-horizontal side planes cannot hide a trace-angle defect by scaling.
Only physical in-rim ring corners contribute. Owner-layer mode now also uses
its actual horizontal/mean-four-normal joints for C4 inner corners, bevel,
clipping, footprint, mirror and back-gap calculations; it no longer optimizes
manufacturing penalties for a different bisector solid. Production C4 remains
on its original branch. Layer assembly independently solves a same-phase
layer-mode smooth twin and applies the existing relief/twin margins; the twin
also receives the independent SAT/corner/bevel audit (30-degree research cap).

The deterministic continuation uses five starts and 600 LM steps, starting
with the original C4 fit and increasing the concurrence weight in fixed stages.
Stage selection resets the retained candidate when its objective changes and
preserves the final stage's best iterate rather than resetting at the terminal
step. These changes do not waive any size, angle, symmetry, relief, rim,
thickness, collision or closure gate. Intermediate high-weight, continuation,
warm and physical-domain experiments are preserved separately in render_tmp;
superseded final/physical cylinder computations were explicitly terminated
(exit 143) after the unified construction superseded them, not counted as
passes or complete results. No infeasibility claim follows from these runs.

Final-source sparse support regression checks every residual under independent
column perturbations away from the zero-tilt point; 14 rectified-plane tests,
five corner-joint tests and warnings-denied library/example clippy pass.
Evidence: `runs/render_tmp/layers-unified-final-targeted.log` and
`layers-perturbed-support.log`. Official checks/acceptance, commits, publishing,
scheduling and owner visual approval have not been performed.

Completed unified runs (both **REJECTED**, not infeasible): cylinder relief .25
290.848 seconds including the failed same-phase smooth twin, 361 perpendicular
closure failures, 360 side-line failures, maxima 0.3881478452 / 0.06481100414
inch respectively; SAT maximum 1.4211e-14 inch, zero SAT failures, maximum
bevel 15.53154910 degrees. Smooth twin C4 fails and explicitly blocks acceptance.
Cone smooth 93.271 seconds, 232 perpendicular / 208 side-line failures,
maxima 0.1092588414 / 0.06914753626 inch; SAT maximum 0.2344662868 inch,
32 SAT failures, maximum bevel 19.63180855 degrees. Cone also has eight rejected
rim slivers and eight collapsed offsets. Thus none of these are passing solids.
No gate has been reclassified or waived. The old passing non-layer route and
previous research artifacts remain intact.

Final review evidence: `runs/render_tmp/layers-unified-summary.json`,
`cyl_layers_unified_full.json`, `cone_layers_unified_full.json`, complete
`*_layers_unified.log`, compact `*_layers_unified.json`, and explicitly named
`*_layers_unified_REJECTED.step`. Both STEP exports succeeded; export evidence
is retained under `*_layers_unified_step_evidence.json`. No SolidWorks approval
claimed. Current obstruction is a nonconverged constrained C4 layer solve plus
reported native rim/offset failures, NOT a mathematical no-solution result.


## Layer-plane root-cause repair (2026-11-30, still research)

Per-corner incidence uncovered a numerical audit defect at the cylinder's
reflection-fixed corner [~0,12.522507290973302,-8.923388959043027]. All four
actual inner displacements lie along approximately [0,.07744894,.99699632],
and their incident-plane residuals are below 3e-15 inch, but the symmetric
Gram eigensolver returned the orthogonal axis [~0,-.99699632,.07744894].
The former .388147845-inch maximum was therefore a false audit witness.
Replaced this null-axis extraction with SVD; exact witness regression passes.
Re-auditing UNCHANGED unified solids gives cylinder .07423202243 inch
(360 failures) and cone .1092588414 inch (232 failures). Neither passes;
no limit was changed. Cone .2344662868-inch SAT penetration is unaffected.

The cone's worst corner has only three retained owners: A000128[4],
A000135[1], A000407[2], at [5.781130589665501,59.633297065135515,
-2.3946226960894217]. The first two owners have a squared `rim_whole`
exposure after neighboring solids fail. Their inner displacements are not
on the surviving joint fan's line, although its side-line residual is tiny.
Thus concurrence of the remaining joint planes is insufficient when C5
has already removed material. The existing solid-error/closure gates
correctly reject this construction; these are not acceptable open boundaries.
Exact owner pieces, SAT pairs and errors: `runs/render_tmp/layers-repair-root-causes.json`.

Also repaired two continuation bookkeeping defects: reset the stage-local
first-feasible stopping marker when changing weights, and select failed
layer iterates/starts by their current objective (with feasible candidates
preferred), not by raw violation COUNT. Previously cylinder start0 with
cost 225295350944/360 violations displaced start2 cost480934/1608 violations.
That concealed the better concurrence candidate; counting constraints is not
a merit function. Production non-layer selection remains unchanged.

Focused verification in Vorona-dev: six corner regressions including the
new exact-axis witness, fourteen C4 regressions including perturbed sparse
support, and warnings-denied library/example clippy pass. Raw check log:
`runs/render_tmp/layers-repair-final-checks.log`; corner log:
`runs/render_tmp/layers-repair-tests.log`. Final corrected two-case runs are
preserved as `*_layers_repair_final_full.json` and their complete start logs.
No acceptance, official dev-check, commit, publication, scheduling, or new
owner approval claimed. Failed candidates are never manufacturing results.


The cost-primary repair exposed an additional conditioning problem rather than
a passing construction: cylinder selected start2 now has side-line failures=0,
but SAT=1.4736825231in and 421 solid errors; cone SAT=.2326937926in with 104
solid errors. Both remain REJECTED. This experiment is explicitly superseded,
not relabeled as progress in manufacturing feasibility; see
`layers-repair-selection-summary.json`.

A separate balanced-objective experiment raises layer manufacturing residual
weights to the final concurrence weight (100000), leaving non-layer mode and
all physical gate thresholds unchanged. This prevents buying collapsed stones
with a low unbalanced equality cost. Its smooth-cone run completes in 95.543s:
232 closure / 224 side-line failures, SAT .09145773468in, eight solid errors,
and clipped-inner deficit .01784913843in; still REJECTED.

Independent read-only review (`layers-numerics-review.md`) identified inverse
inner-joint poles and a remaining early-stage-exit path. Final source now
rejects layer inversions with abs(unit-normal determinant)<1e-8 (matching
native solid construction) and rejects LM trials that change a current
inner-joint determinant's sign. This keeps steps on one inverse-map branch;
it does not waive invalid initial geometry or any final audit. A signed-pole
regression is added. Layer feasibility settling may only exit in the final
continuation stage. Fifteen focused C4 tests and warnings-denied clippy pass.
Branch-source/binary SHA256 identity is saved beside final `*_layers_branch*`
runs. Other dirty work and all superseded raw evidence remain intact.


Final branch-safe runs completed, both REJECTED (not infeasible): cylinder
225.535946s, 360 perpendicular / 360 side-line failures, maxima
.07548886401/.06516619914in, SAT1.421e-14in, zero SAT failures. Native C4
manufacturing deficits are nonpositive, but ring concurrence still fails;
independent same-phase smooth twin also fails and remains blocking. Cone
98.172300s, 232 perpendicular / 224 side-line failures, maxima
.1071002694/.08296961146in, SAT .09145773468in with eight intersecting pairs;
eight physical-rim slivers remain, all explicitly rejected. Cone's worst
side-line witness has all four owners A000113[0], A000121[3], A000379[1],
A000380[0] at [3.23036974355,52.2231965498,5.13395894701], perpendicular
.1008196360in. Thus the remaining ring defect is not explained solely by
missing rim owners or the corrected eigen-axis bug. Full final metrics,
per-corner witnesses, limits and errors: `layers-branch-summary.json`.

These fixed-cap trajectories do NOT establish a need to change the owner's
geometry requirements. The next unresolved engineering work is constrained
feasibility restoration for ring concurrence together with native inner/
clipped geometry, rather than larger equality weights alone. No owner
constraint-relaxation request or proof of no solution is justified here.
No STEP was exported from the new rejected runs and no publication occurred.

## Constrained restoration continuation — 2026-11-30 (blocked, not solved)

Added layer-only exact positive-part feasibility restoration after initial fit,
removing positional preferences/artificial margins from that phase only;
branch-preserving 16-fraction backtracking and a fixed 800-CG cap. Every exact
C4/C5/A08 gate remains unchanged. This is bounded least-squares restoration,
not a certified active-set/SQP solve, and SAT remains an independent audit.

Concrete rim-model fix: layer C4 previously clipped at threshold1e-12 without
penalizing C5's actual 1.5-inch partial enclosing-square minimum. It now uses
the same native `rims::enclosing_square` with a continuous deficit, preserving
a restoring derivative instead of a flat Sliver=1 residual. Non-layer behavior
is unchanged. Two new regressions verify exact gate/geometry invariance during
restoration and the continuous native sliver deficit. Seventeen C4 tests, six
corner tests, focused warnings-denied library/example clippy and diff-check pass.
Initial fresh-target clippy E0463 serde failure was retained; established-target
retry/final checks pass. No full checks/acceptance were run.

Final two requested cases remain REJECTED. Cylinder relief.25: 788.134437s
including independent same-phase smooth twin (365.772369s; all five starts
fail C4), 360 closure/side-line failures, maxima .07327620490/.06247423895in,
SAT2.132e-14in (zero failures), min-edge deficit .04557521019in. Cone smooth:
278.656846s, 240 closure/224 side-line failures, maxima .12335122061/
.09057147144in, SAT .09491949408in with16 failures; sixteen rejected physical
rim slivers leave344/360 retained pieces; max bevel30.0009656122deg violates
the unchanged30deg research cap. Positive outer/inner/clipped deficits also
remain blocking. The first experiment removed cone SAT/sliver errors but still
failed ring/edge gates; the actual-footprint repair changed the local basin
and regressed those errors. Both experiments are preserved, never passed.

Full evidence/review: `runs/render_tmp/layers-restoration-REVIEW.md`,
`layers-restoration-summary.json`, `layers-restoration-starts-and-twin.json`,
`*_layers_restoration_final_full.json`, complete per-start/twin logs,
`*_layers_restoration_final_REJECTED.step` and STEP export evidence. Both STEP
exports succeeded; no SolidWorks approval. Source/binary hashes and rebuild
provenance (cfg-only regression added after trajectory launch) are explicit in
the review. No deterministic repeat certification, acceptance, commits,
publication or scheduling. This remains a numerical blocker, not an
infeasibility proof or justification for changing owner constraints.


Explicit-only owner continuation: ring corners pinned to adjacent polygon planes and physical seed-row midpoint; ring slides eliminated; same-row slides/native objectives/gates/phase search retained. C5 prescribed level/mean-four-normal joints, audits only. Cylinder .25 and cone smooth pass native C4/C5, twin/symmetry, SAT and 30-degree cap, but respectively 360 and 224 ring corners fail 0.001-inch shared-line closure (mid corners pass). All outputs remain REJECTED. Complete evidence: `runs/render_tmp/layers-explicit-REVIEW.md` and `layers-explicit-summary.json`; requested compact cylinder `cyl_layers_explicit.json`; rejected STEP review artifacts explicitly labeled. No new optimizer, coupled residual, official check/acceptance, commit, publication or scheduling. Production route not promoted to rejected explicit geometry.


Owner closure correction continuation: above/below ring lines now audited independently, all incident ring inner points remain level; mid-layer unchanged. Both requested native reruns close to <1.7e-14in without geometry changes. Cylinder relief .25 passes all declared research gates (0/122496 uncovered samples); cone smooth remains REJECTED on 272/79808 uncovered samples, all .04in deep and outside nearest front planes. No gate weakened. Full sampling definition, detailed diagnostics, movement medians, artifacts and eight passing regressions/focused clippy: `runs/render_tmp/layers-independent-REVIEW.md` and `layers-independent-summary.json`. Parent retains official checks/publication. No new optimizer, commit, acceptance or scheduling.

## Owner own-front occupancy correction — 2026-11-30

Gating void samples now originate on each incident stone's own front polygon,
within .12in of every non-rim corner, move inward on its own front normal at .02in
depth increments through exact .8 thickness, and test occupancy in ANY stone.
Old tangent disk is informational only. No geometry or optimizer change.
Fresh cylinder relief .25 and cone smooth: 0/967395 and 0/630000 uncovered,
both NATIVE_CANDIDATE with all other native gates unchanged/pass; old tangent
counts remain 0/122496 and 272/79808 informational. Full definitions, all metrics,
logs, compact/full JSON, identical-geometry STEP provenance and focused checks:
`runs/render_tmp/layers-frontface-REVIEW.md` / `layers-frontface-summary.json`.
Parent owns official dev-check/NAS. No acceptance/commit/scheduling/publication.

## Owner back-node two-step continuation — 2026-11-30, REJECTED

Implemented isolated `corner_joint_back_nodes`: frozen-front least-squares Q from
incident inward-offset planes, shared front-edge-containing plane best fitting
its two endpoint Qs, native constant-thickness rebuild and full audits. Cylinder
relief.25 / cone smooth both reject: maximum spread .115369576592/.125373036762in,
SAT .110897138891/.065210330127in (180/120 failed pairs), own-front void
0/967395 and40/630000. Maximum bevel14.947506258/19.738570827deg; ring-plane tilt
max5.201938291/3.695267307deg. All552/360 solids build, zero invalid convex solids;
front arrays byte-identical. LS node residual max .005416493653/.011563134949in.

Step2 reuses the EXISTING C4 symmetric representative sparse GN with signed
incident-offset concurrency residuals, analytically warm-started from accepted
cone fronts. No new optimizer/unknowns/dependency or production route. A conservative
experimental .02in movement cap was selected (task gave no numerical limit).
All five warm starts are identical, not independent basins; iteration67 reaches
cap with1376 remaining incidence violations, all original native deficits
nonpositive. Maximum/median movement .02000000000097439/.0002522587956424218in.
Rebuilding with Step1 gives spread .125366240469in, SAT .065212219328in (136pairs),
void16/629760, max bevel19.602266760deg, max ring tilt3.711747670deg: REJECTED.
Cylinder remains unchanged from Step1. No extra fallback attempted.

Full evidence `runs/render_tmp/back-nodes-REVIEW.md`, `back-nodes-summary.json`,
`*_back_nodes_step*_full.json`, cone front solve/start logs and source/binary hashes.
Six C4 geometry regressions (including new all-column sparse-support/movement-cap
check), nine joint regressions and focused warnings-denied lib/examples clippy pass
in Vorona-dev. Initial build/lint errors retained. These numerical failures do not
prove infeasibility. No official dev-check/acceptance, STEP export, commit,
publication or scheduling; parent owns remaining checks/publication.

## Owner decision — 2026-11-30: back alignment rejected, layer planes approved

This owner decision supersedes the unresolved/no-infeasibility statements above
for A06 back alignment. With constant-thickness flat backs, four offset planes
meet at one back point only at a conical corner: opposite face-angle sums must
agree. A06 ring corners have tri+tri approximately120 degrees versus hex+hex
approximately240 degrees. The owner rejects back alignment as infeasible for
A06; this is the owner's geometric decision, not a conclusion inferred from
local numerical nonconvergence. Keep every row-march/back-node artifact and
source as REJECTED evidence; do not delete or promote them.

From `runs/render_tmp/layers-march-REVIEW.md` (spread max/median inches,
bevel max degrees, SAT max inches):

| Case/method | Spread max / median | Bevel max | SAT max |
| --- | ---: | ---: | ---: |
| cylinder bottom-up | .403587947 / .130523576 | 50.806221 | .000655044 |
| cylinder middle-out | .569504317 / .111921496 | 55.114878 | .363043498 |
| cylinder LS w=.0001 | .095591954 / .081570333 | 29.998385 | .074599149 |
| cone bottom-up | .679154771 / .249163327 | 55.947158 | 1.78e-14 |
| cone middle-out | .669500079 / .235836006 | 55.893194 | 1.78e-14 |
| cone LS w=.0001 | .149500804 / .141382824 | 29.999023 | 1.78e-14 |

All attempts had zero own-front uncovered and per-side closure failures; those
passes do not override rejected spread/bevel/SAT results. Complete tradeoffs,
all three LS weights and per-row numbers remain in the cited report.

From `runs/render_tmp/back-nodes-REVIEW.md`:

| Case | Spread max / median inches | SAT max inches | Failed pairs | Own-front uncovered/tested | Max bevel degrees |
| --- | ---: | ---: | ---: | ---: | ---: |
| cylinder Step1/2 | .115369576592 / .0611393596803 | .110897138891 | 180 | 0/967395 | 14.947506258 |
| cone Step1 | .125373036762 / .0792666636157 | .0652103301267 | 120 | 40/630000 | 19.7385708275 |
| cone Step2 | .125366240469 / .0792433310557 | .0652122193279 | 136 | 16/629760 | 19.6022667601 |

Cone Step2 front movement max/median .02000000000097439/.0002522587956424218in;
1376 offset-concurrency incidences still failed. Ring-tilt and all warm-start
reports are retained with the evidence.

**Approved production construction:** `cyl/cone_layers_frontface` method:
explicit horizontal ring-front intersections; level ring joint planes;
mean-incident-normal mid-corner joint directions. Accept the inside joint-line
jog/corner spread as visual-only, report max/median, do not gate it or optimize
it away. SAT <=.001in, zero own-front uncovered samples, per-side closure,
native manufacturing/symmetry/rim/twin gates remain mandatory. Report bevels
and front movement, including baseline provenance. Concurrent, connector,
option-B, row-march and back-node variants stay isolated explicit research APIs
or examples and never enter production selection. A05 remains unchanged.

Production integration is implemented in `solve_assembly_reporting`; it invokes
only the approved explicit layer solve, records `layer_audit` and
`own_front_void_audit`, and rejects failed audits. `a06_report` reports all
requested shape metrics against retained pre-layer native evidence. Official
parent checks/acceptance, publication and commit remain pending; no merge is
authorized by this decision.

## Production acceptance and owner angle review — 2026-11-30

`make dev-check` passed (`runs/logs/corner-joints-1831.log`). Full 10-lane
acceptance `runs/logs/acceptance-20261201T023722Z-37407` exited 0; all 14
required cases passed. Maximum SAT penetration was <= 0.00066 inch, with zero
own-front uncovered samples and zero per-side closure failures. Report-only
random/doubled timeouts remain separately reported in the acceptance logs.
The auto-published `Nov 30/1837 corner-joints e8866ef-dirty PASS` is the owner
review artifact. C6 remains held; no merge is authorized pending owner review.

For the owner-supplied pre-layer comparison, constant symmetric bevel max/p95
in degrees increased for flare from 41.0/17.9 to 47.8/37.9, and for vase from
30.9/15.2 to 37.4/28.1. The owner is reviewing flare/vase joint angles before
any merge. These comparison baseline values are distinct from the native
movement-baseline files referenced by the acceptance JSON.

The following are production acceptance max/p95 bevels (degrees; p95 is the
nearest-rank 95th percentile of piece-edge bevels), and max inside jog (inches,
corner spread). Smooth and symmetric are listed separately for every required
shape/profile configuration:

| Shape | Profile | Case | Bevel max/p95 | Inside jog max |
| --- | --- | --- | --- | ---: |
| Cylinder | constant | smooth | 13.048 / 13.022 | 0.106 |
| Cylinder | constant | symmetric | 16.312 / 13.337 | 0.154 |
| Cone | constant | smooth | 22.613 / 19.535 | 0.169 |
| Cone | constant | symmetric | 27.409 / 19.736 | 0.228 |
| Cone | proportional | smooth | 19.630 / 19.560 | 0.167 |
| Cone | proportional | symmetric | 20.513 / 20.152 | 0.192 |
| Flare | constant | smooth | 45.199 / 38.911 | 0.268 |
| Flare | constant | symmetric | 47.805 / 37.884 | 0.312 |
| Flare | proportional | smooth | 30.488 / 28.878 | 0.184 |
| Flare | proportional | symmetric | 33.203 / 28.516 | 0.217 |
| Vase | constant | smooth | 33.108 / 29.595 | 0.199 |
| Vase | constant | symmetric | 37.404 / 28.112 | 0.239 |
| Vase | proportional | smooth | 29.182 / 24.008 | 0.174 |
| Vase | proportional | symmetric | 32.429 / 20.286 | 0.210 |
