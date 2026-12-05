# Joint-balance research — 2026-12-04

Base `1bf1b26`, isolated `task/joint-balance`. No production routing change, merge, publication or scheduling. All geometry in Rust; all Rust execution in Vorona-dev. Official checks remain parent-owned.

## Definitions

Angles use oriented interior face/side dihedrals: `abs(asin(n·face_A)+asin(n·face_B))`, with shared unit side normal `n`. This distinguishes widening from narrowing; folding angles to acute unsigned plane angles incorrectly hides the 61-degree flare ring imbalance. Each shared edge counted once. Ring means both endpoints equal Y to 1e-7 inch. Ratios are 3-D polygon area magnitudes, exclude partial pieces. Median averages the two middle samples.

## All 14 production layer-plane acceptance baselines

Authoritative archived acceptance: sibling `corner-joints/runs/logs/acceptance-20261201T023722Z-37407`. SHA-256 manifest in `runs/logs/joint-balance/baseline-manifest.json`. These are audits of archived accepted geometry, not a fresh official acceptance run.

| Case | All max/median ° | Ring max/median ° | Slanted max/median ° | Triangle ratio min/median/max | Hex ratio min/median/max |
|---|---|---|---|---|---|
| cone_9_to_6-constant-smooth | 24.7518/10.0159 | 24.7518/16.1784 | 13.3653/8.8932 | 0.97664/1.00188/1.02781 | 0.91556/0.92973/0.93936 |
| cone_9_to_6-constant-symmetric | 27.9163/10.1668 | 27.9163/16.0356 | 14.5559/8.6053 | 0.93635/1.00001/1.07515 | 0.91258/0.92849/0.93840 |
| cone_9_to_6-proportional-smooth | 18.8596/13.0857 | 18.8596/13.0937 | 13.6267/13.0857 | 0.97817/1.00976/1.02325 | 0.91511/0.92760/0.93844 |
| cone_9_to_6-proportional-symmetric | 22.0463/13.1828 | 22.0463/12.9061 | 17.0675/13.5386 | 0.95402/1.00060/1.05072 | 0.91251/0.92812/0.93644 |
| cylinder-constant-smooth | 8.8854/8.6946 | 8.6972/8.6946 | 8.8854/8.6936 | 0.99606/1.00005/1.00396 | 0.94288/0.94315/0.94349 |
| cylinder-constant-symmetric | 15.6693/8.9652 | 15.6693/8.4443 | 9.8982/8.9652 | 0.94537/0.99930/1.05882 | 0.94083/0.94192/0.94351 |
| flare-constant-smooth | 61.4730/8.7030 | 61.4730/34.1510 | 11.9901/6.5234 | 0.89218/1.02455/1.17245 | 0.92545/0.94990/0.96303 |
| flare-constant-symmetric | 67.2042/7.2171 | 67.2042/37.0657 | 13.9157/5.4634 | 0.87702/1.00894/1.19877 | 0.92728/0.94780/0.95926 |
| flare-proportional-smooth | 45.7944/13.0544 | 45.7944/32.9938 | 13.7493/12.5034 | 0.90750/1.00703/1.10036 | 0.93225/0.94536/0.95434 |
| flare-proportional-symmetric | 50.8122/13.3736 | 50.8122/34.7687 | 15.7858/12.7823 | 0.89712/1.00692/1.11785 | 0.92694/0.94496/0.95359 |
| vase_bulge-constant-smooth | 49.3977/7.7919 | 49.3977/22.3832 | 12.7595/5.5865 | 0.89618/0.98548/1.15381 | 0.92114/0.94047/0.94713 |
| vase_bulge-constant-symmetric | 55.1896/7.3733 | 55.1896/24.8540 | 13.8586/5.6387 | 0.87826/0.97333/1.18488 | 0.92070/0.93970/0.94637 |
| vase_bulge-proportional-smooth | 47.0101/12.6681 | 47.0101/21.1293 | 13.5307/12.6101 | 0.90712/0.99047/1.11362 | 0.92668/0.94049/0.94697 |
| vase_bulge-proportional-symmetric | 50.7820/13.0891 | 50.7820/19.2446 | 16.2115/12.8684 | 0.89108/0.98435/1.11133 | 0.92705/0.94054/0.94588 |

## Bisector everywhere

All front corners frozen: movement max/median **0/0**. All solids rebuilt successfully. Every shared joint exact to numerical precision. SAT uses complete convex polyhedron axes; invalid-convex reporting is retained.

| Shape | Imbalance max/median ° | SAT inch | Void width ≥ inch | Deepest sampled void inch | Gate |
|---|---|---|---|---|---|
| cone_9_to_6-constant-smooth | 1.38e-13/1.91e-14 | 0.08920703 | 0.11448709 | 0.37500 | REJECTED |
| cylinder-constant-symmetric | 1.67e-12/3.5e-14 | 0.06537034 | 0.05951660 | 0.37500 | REJECTED |
| flare-constant-smooth | 8.67e-14/1.91e-14 | 0.06653985 | 0.23158796 | 0.37500 | REJECTED |
| vase_bulge-constant-smooth | 1.55e-13/2.23e-14 | 0.07727968 | 0.09797533 | 0.37500 | REJECTED |

Per-corner width/depth and witnesses, plus overlap chord lengths and deepest sampled overlaps, are recorded in each raw `*-bisector.json` under `corner_gaps.corners`. Largest widths use exact interval-union clipping on 32 diameter directions per incident own-front plane, radius .3 inch clipped to front domain, 75 depths through full .375-inch thickness. Width maxima are **lower bounds** over finite sampled sections, not a continuous void certificate. Every case already exceeds .015; no finer audit can reverse these witnessed rejections. Depth is sampled inward distance from the corresponding outer face, not independently certified void-component extent. Overlap chord is not SAT penetration; both are retained.

### Bisector overlap dimensions

Largest overlap chord on sampled sections / deepest sampled overlap, inch:

| Cylinder relief .25 | Cone smooth | Flare smooth | Vase smooth |
|---|---|---|---|
| .12275967 / .375 | .17935747 / .375 | .11232517 / .375 | .14149425 / .375 |

These chord widths describe local solid overlap on sampled lines, not the distinct global SAT penetration metric.

## Pair-plane / existing C4 objective

Research-only opt-in `solve_pair_balance`; original C4 residuals and manufacturing gates retained, plus oriented taper residuals weighted 10. Hard .3-inch Euclidean movement cap versus same-phase layer C4 reference, initialized from reference planes. Deterministic five starts / 150 iterations, no randomness added. Pair choices use edge-exclusive deterministic implication constraints. Two selected opposite edges share their three-point plane; exactly collinear edges use edge × mean incident normal. Remaining unselected edges use exact front-face bisectors. Two three-way half-lines may differ; no all-four common-axis constraint imposed.

Important constraint interaction: an edge continued at one endpoint can be nominally free at its other endpoint. Its plane is globally shared and cannot simultaneously be replaced there by a different exact bisector. The C4 balance residual seeks compatibility; residual nonzero means this stronger exact-free-bisector condition is NOT achieved. These results must not be represented as satisfying that condition. Assignment mirror symmetry is not independently established; no candidate is approved.

| Shape | C4 | Movement max/median inch | All imbalance max/median ° | SAT inch | Void width ≥ inch | Gate |
|---|---|---|---|---|---|---|
| cone_9_to_6 | True | 0.26840885/0.07136119 | 23.22838/11.31066 | 0.11171487 | 0.12798544 | REJECTED |
| cylinder | True | 0.20257487/0.01630121 | 138.78900/12.15690 | 0.12108098 | 0.26249779 | REJECTED |
| flare | True | 0.27867019/0.13514347 | 77.30071/19.36629 | 0.16036114 | 0.21004445 | REJECTED |
| vase_bulge | True | 0.25434747/0.10227234 | 70.93857/17.97013 | 0.00000000 | 0.21230625 | REJECTED |

### Pair ring/slanted imbalance and complete-stone area ratios

| Shape | Ring max/median ° | Slanted max/median ° | Triangles min/median/max | Hexagons min/median/max |
|---|---|---|---|---|
| cone_9_to_6-pair | 23.22838/16.52373 | 19.46237/8.12674 | 0.89220/0.94107/0.99164 | 0.93473/0.94676/0.95530 |
| cylinder-pair | 15.79339/8.53452 | 138.78900/14.34582 | 0.01670/0.98545/1.70158 | 0.48114/0.98402/1.05078 |
| flare-pair | 59.47193/32.42150 | 77.30071/17.46828 | 0.60710/0.78590/1.25088 | 0.93883/0.94988/0.95757 |
| vase_bulge-pair | 48.20101/21.28823 | 70.93857/16.54872 | 0.63421/0.97228/1.22878 | 0.93080/0.93783/0.94727 |

All measured pair plans have `max_edge_continuations=1`, enforced by assertion and recorded in raw outputs. The full plan, all C4 starts, final geometry, clipping/solid errors, closure result, edge metrics, areas, SAT and per-corner width/depth evidence are retained. C4 success alone is NOT a paired-solid acceptance. Front movement is corner-index matched to pre-solve C4 reference; clipped partial topology changes are not disguised as zero motion.

## Gate decision

**No owner-review candidates.** Bisectors fail both SAT ≤.001 inch and witnessed void ≤.015 inch. Pair outputs all fail witnessed void ≤.015 inch; several also fail SAT and/or native solid diagnostics. Vase near-zero SAT is not a pass because voids fail. No publication authorized or performed. No claim of impossibility or manufacturing certification.

## Reproduction

```sh
docker exec -e CARGO_TARGET_DIR=/tmp/vstone-joint-balance-target \
  -w /src/runs/worktrees/joint-balance/core Vorona-dev \
  cargo build --release --example joint_balance --example joint_balance_pair
python3 scripts/joint_balance_research.py
```

Runner uses preserved acceptance sources and exact input JSON under `runs/logs/joint-balance/`; runs four independent jobs with 240-second external research limits, retains statuses, stderr and source hashes. Numerical solvers themselves have deterministic iteration limits. Initial triangle-face-index panics preserved under `failed-initial/`, subsequently fixed by constructing auxiliary triangle planes from current front vertices. Earlier compile/clippy logs retained; final check logs are distinguished by `final`.

Official `make dev-check` and acceptance not run by this subagent. Targeted tests and clippy are development evidence only.

Development checks: 3 audit unit tests; 1 pair construction regression; 1 production-routing regression passed. Focused clippy passed (`clippy-complete.log`), `cargo fmt` applied. Production-routing regression compares actual production output with explicit-layer output and verifies actual SAT/closure/own-front occupancy. No schema/dependency/Python-package changes.

Native final pair diagnostics: cylinder 504 side/stone manufacturing violations; cone 8 solid errors; flare 8 solid errors; vase no native assembly errors but witnessed void width .212306 inch. Every delivered convex solid passed the native convexity audit. SAT of a subset with missing pieces (cone/flare) is not full-assembly clearance certification.
