# E — concurrent corner joints (CORE)

Depends on C5/C6 and A06 outer geometry; owner request A08.

- [x] Preserve dirty sliced-surface work; isolated task/corner-joints from main.
- [x] Preserve zero requested gap, constant thickness, frozen outer, hard 60° cap.
- [x] Audit unchanged-main cylinder before candidate solve.
- [x] Implement corrected line closure and complete convex SAT penetration.
- [x] Retain sphere and point-spread only as informational cross-checks.
- [x] Remove equal-depth solver objective; preserve rejected-candidate audit.
- [x] Targeted Rust regressions and focused clippy.
- [x] Cylinder passing native candidate (sparse global LM; full corrected audit passes).
- [x] A06 required native 14-case extension with deterministic repeats; A07 explicitly skipped.
- [ ] Production integration, official checks, publication/commit/push (parent).

## Agent notes

Earlier point-diameter infeasibility claim is RETRACTED for corrected line metric.
See A08 for failed corner identities, cause, complete metrics and artifacts.
No claim that all solvers fail. No production/C2 change, official dev-check,
acceptance, publication, commit/push or scheduling performed.

Sparse global LM continuation: cylinder accepted, frozen outer and constant thickness
verified; all native hard gates pass. See A08 latest section and global-lm artifacts.
Five targeted tests and focused warnings-denied clippy pass. Official checks not run.


Production continuation: integration completed; A06 required native matrix 8/14
passes, six required side-plane-line failures remain (smooth vase both policies,
flare smooth/relief both policies). Hard gates remain blocking, no waiver or
infeasibility claim. See A08 final section and a06-feasible artifacts. Official
checks/owner review/publication remain parent-owned; A07 skipped.


Exact-refinement continuation: all 14 required native A06 cases now pass with
byte-identical repeats and unchanged gates; maximum side-line 4.182e-8 inch.
Analytic direction Jacobians plus basin-preserving unbiased refinement resolve
all six former numerical failures. First 300-step refinement experiment rejected
for cone back-gap; preserved under a06-refinement. Final artifacts and per-case
frozen outer/thickness verification: a06-refinement-final/refinement-summary.json.
Five focused tests and warnings-denied library clippy pass. Official checks,
numbered production stages, owner review, commit/publication remain parent-owned.

Owner option B bounded single-case experiment: `core/examples/corner_joint_b.rs`
uses one rotation per shared frozen edge, bisector initialization, 30-degree cap,
convex-solid rebuild rejection, and full SAT objective/audit. It deliberately does
not enforce concurrent corner-line closure (option B permits back voids). Research
only: angle preference is a small regularizer, not a certified lexicographic global
minimum; no infeasibility proof. See runs/render_tmp/cyl_joints_b* for evidence.
No official checks, other cases, publishing, commits, merge or followups.

Owner layer-plane continuation 2026-11-30: added explicit research C4 horizontal
ring intersection and C5 shared-layer/mean-four-normal joints. Two requested
cases run; native size/angle/symmetry/rim gates and <=30-degree measured bevels
pass, SAT <=.001 passes. **Blocked** on inner ring-corner closure: cylinder
0.080617in, cone 0.087015in, both >.001. Candidate outputs/STEPs explicitly
REJECTED. This is not an infeasibility claim; concurrent ring constraints remain
uncoupled in C4. A08 records owner decision, metrics, witnesses and artifacts.
Production route remains unchanged to avoid accepting these rejected candidates.
No full acceptance, commits, scheduling or publication.

Coupled-layer follow-up: explicit ring-concurrence residuals and sparse graph,
normalized horizontal traces, deterministic weight continuation and stage-local
selection, actual owner-joint C4 manufacturing penalties, same-phase layer
smooth twin plus independent twin audit implemented. Full sparse-support check
at perturbed unknowns passes; 14 C4 and five corner tests plus focused clippy
pass. Native candidates still require all unchanged gates; no passing layer
solution or infeasibility claim. See A08 coupled-layer continuation and
runs/render_tmp/*layers_unified* review evidence. Superseded experiments remain
preserved; no commits, publication, scheduling or official acceptance.


Layer-plane root-cause follow-up (2026-11-30): corrected a false cylinder
closure witness caused by the Gram symmetric-eigen null axis; SVD with the
exact per-corner regression lowers unchanged-solid maximum .388148 to
.074232in, still failing. Repaired continuation stage stopping and failed
candidate merit selection; then balanced manufacturing weights and added
inner-joint inverse-branch safeguards (unit determinant floor1e-8 and
same-sign accepted trials). Non-layer production route unchanged; no gates
waived. Fifteen C4 and six corner regressions plus focused clippy pass.
Final two-case evidence is `runs/render_tmp/*_layers_branch*`, exact source
and binary SHA256 under `layers-branch-*.sha256`. Earlier rejected experiments
and independent read-only review are preserved; see A08 detailed notes.
This is not a passing layer solution or an infeasibility proof. No owner
relaxation is justified by local solver failures alone. Official acceptance,
commit, publication, scheduling and SolidWorks approval were not performed.

Constrained-restoration continuation: added exact positive-part restoration,
branch-preserving backtracking and the missing native1.5-inch partial-footprint
constraint (continuous derivative).17 C4/six audit tests and focused clippy pass.
Both requested cases and same-phase cylinder twin remain REJECTED; full metrics,
all starts, source/binary provenance and rejected STEP reviews are preserved in
`runs/render_tmp/layers-restoration-REVIEW.md`. No infeasibility/owner relaxation
claim, acceptance, commit, publication or scheduling. See A08 latest section.


Explicit-only owner continuation: ring corners pinned to adjacent polygon planes and physical seed-row midpoint; ring slides eliminated; same-row slides/native objectives/gates/phase search retained. C5 prescribed level/mean-four-normal joints, audits only. Cylinder .25 and cone smooth pass native C4/C5, twin/symmetry, SAT and 30-degree cap, but respectively 360 and 224 ring corners fail 0.001-inch shared-line closure (mid corners pass). All outputs remain REJECTED. Complete evidence: `runs/render_tmp/layers-explicit-REVIEW.md` and `layers-explicit-summary.json`; requested compact cylinder `cyl_layers_explicit.json`; rejected STEP review artifacts explicitly labeled. No new optimizer, coupled residual, official check/acceptance, commit, publication or scheduling. Production route not promoted to rejected explicit geometry.


Owner closure correction continuation: above/below ring lines now audited independently, all incident ring inner points remain level; mid-layer unchanged. Both requested native reruns close to <1.7e-14in without geometry changes. Cylinder relief .25 passes all declared research gates (0/122496 uncovered samples); cone smooth remains REJECTED on 272/79808 uncovered samples, all .04in deep and outside nearest front planes. No gate weakened. Full sampling definition, detailed diagnostics, movement medians, artifacts and eight passing regressions/focused clippy: `runs/render_tmp/layers-independent-REVIEW.md` and `layers-independent-summary.json`. Parent retains official checks/publication. No new optimizer, commit, acceptance or scheduling.

Owner own-front sampling correction: gate replaced by per-incident-stone front-plane
.02in lattice clipped to outer polygon within .12in of corner, inward own normal
depths .02 through exact .8 thickness. Old tangent disk informational only.
Fresh cylinder relief .25 / cone smooth pass: respectively 0/967395 and 0/630000
uncovered; complete assemblies/C4/audits unchanged. Nine focused corner regressions
and focused warnings-denied clippy pass. Full metrics/artifacts and sampler definition:
`runs/render_tmp/layers-frontface-REVIEW.md`, `layers-frontface-summary.json`.
Official dev-check/NAS parent-owned; no acceptance, commit, scheduling or publication.

Back-alignment diagnostic: new isolated `corner_joint_back_layers` example freezes
accepted own-front-face outer polygons and mid joints; independent shared ring-edge
rotation trials fail spread/SAT/void/per-side closure gates on both requested cases.
This is NOT the requested coupled ring-trace row march, and task remains incomplete.
Bottom-up/middle-out order is uncoupled; three endpoint fit weights cannot establish
owner construction feasibility. Detailed honest metrics and rejected STEPs:
`runs/render_tmp/layers-back-REVIEW.md`. No production change, gate relaxation,
commit, official check, publication or scheduling.

Actual owner row-march continuation supersedes the incomplete independent-edge
diagnostic: `core/examples/corner_joint_row_march.rs` now implements the coupled
ring-trace construction, mandatory middle-out retry and only then exact-mid-
concurrency direction least-squares for w=.0001/.001/.01. Frozen full C4 graph and
authoritative topology retain outside-rim mid corners; clipped-only prototype was
corrected, not promoted. Initial rebuilt solids agree within1.14e-14in. All five
attempts on each requested case are REJECTED: marches exceed30deg; least-squares
still exceeds .005in spread, and cylinder fallback SAT also fails. All preserve
outer polygons, fixed horizontal planes, front-face void=0 and per-side closure.
Source/provenance, exact failure witnesses, per-row metrics, all attempt solids,
selected rejected STEPs and README-ready evidence: `runs/render_tmp/layers-march-REVIEW.md`.
Two focused regressions and example clippy pass in Vorona-dev. No production route,
contract/gate/tolerance change, official check, publication, commit or scheduling.
No claim that all possible direction solves fail or that owner relaxation is needed.

Owner back-node two-step task: implemented frozen-front offset-plane LS nodes and
shared edge-plane endpoint fit; then added offset concurrency residuals to EXISTING
C4 symmetric representative solve with conservative .02in front movement cap.
Both Step1 requested cases and Step2 cone remain REJECTED on spread/SAT; cone
also fails own-front void. No extra fallback. Full exact metrics, gate separation,
all warm-start attempts, artifacts and checks: `runs/render_tmp/back-nodes-REVIEW.md`.
Six C4 geometry and nine joint regressions plus focused warnings-denied clippy pass.
Parent retains official checks/publication; no commit, acceptance or scheduling.

Owner decision 2026-11-30 supersedes the earlier concurrent production candidate:
back alignment is rejected for A06; inside layer-plane jog is accepted visual-only.
A08 now records conical-corner rationale and rejected row-march/back-node numbers.
Production `solve_assembly_reporting` selects the approved explicit layer method,
not the concurrent optimizer. Native clipped-solid/twin checks remain; independent
layer SAT, per-side closure and own-front void audits now reject production failures.
A06 report includes bevel/jog/front-movement metrics and baseline provenance.
Focused production-routing regression, nine corner regressions, three validation
regressions and warnings-denied clippy pass in Vorona-dev. Logs:
`runs/render_tmp/layers-production-route-test.log`, `layers-production-focused.log`,
`layers-production-clippy-final.log`. Parent owns official dev-check, full parallel
acceptance, publication and commit; no completion claim until those gates pass.
