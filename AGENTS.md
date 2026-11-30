# AGENTS.md — rules for every agent working in this repo

Read this file, `PLAN.md`, and your task card in `tasks/` before touching code.
The project owner is Jerry. He approves contract changes and does visual checks in SolidWorks.

## 1. Who does what

| Agent | Model | Owns | Never touches |
| --- | --- | --- | --- |
| CORE | ChatGPT | `core/` (Rust crate): all geometry, all algorithms, all randomness | `py/` (except reading it) |
| SHELL | Qwen3-Coder 32B (+ sub-agents) | `py/` (Python package): config, STEP in/out, PDF/CSV, CLI, preview export | `core/src/` |
| OWNER | Jerry | `docs/SPEC.md`, `docs/INTERFACE.md` approval, visual gates | — |

Task cards are tagged `CORE`, `SHELL` or `GATE` (a check only Jerry can do).

**Hard boundary:** every computation that decides geometry happens in Rust. Python only
reads files, converts formats, draws pictures and writes files. If a SHELL task seems to
need math on tile geometry (anything beyond applying a 4×4 transform), stop and escalate.

## 2. Escalation

- SHELL needs a change in core output or behaviour → write `docs/requests/NNN-short-name.md`
  (what, why, example) and stop that part of the task. Do not work around it in Python.
- Anyone needs to change `docs/INTERFACE.md` or the JSON schemas → open a request; Jerry approves;
  CORE implements it; SHELL updates its mirror in the same pull request or the next one.
- A task card is wrong or impossible → write the problem at the bottom of the card under
  `## Agent notes`, and stop.

## 3. Determinism rules (CORE — mandatory)

Same input JSON + same seed must give byte-identical output JSON on the same machine,
and values equal within 1e-9 in on any machine.

1. All randomness comes from one `rand_chacha::ChaCha8Rng` seeded from `params.seed`.
   Never `thread_rng`, never time, never addresses, never environment.
2. No `HashMap`/`HashSet` iteration that can affect output. Use `Vec`, `BTreeMap`, `BTreeSet`.
3. Every sort uses a total order: `f64::total_cmp`, ties broken by stable integer index.
4. No parallelism in v1. (Later: `rayon` only for pure maps collected in order.)
5. Iterative solvers stop on fixed iteration caps and fixed thresholds. No wall-clock timeouts.
6. `f64` everywhere. No `f32`, no fast-math, no `mul_add` unless used everywhere consistently.
7. Floats are serialized with `serde_json` defaults. Output keys follow struct field order.
8. `cargo test` includes a determinism test: run the same input twice, compare SHA-256 of output.

SHELL rules: no randomness at all; iterate pieces in id order; write files in a fixed order;
STEP headers get a fixed timestamp (`1970-01-01T00:00:00`) so files are reproducible.

## 4. Units and tolerances

- Inches, `f64`, right-handed, Y up. Revolve axis = global Y.
- Angles in the JSON are degrees; inside the code use radians.
- Shared constants live in one place each: `core/src/tol.rs` and `py/vstone/tol.py`.
  `GEOM_EPS = 1e-9`, `CORNER_ON_SURFACE_TOL = 1e-3`, `JOINT_MATCH_TOL = 1e-4`.

## 5. How to work a task

1. Create branch `task/<card-id>` (example `task/C3-topology`).
2. Read the card's **Depends on** cards and `docs/` sections it names.
3. Write or update tests first when the card lists acceptance tests.
4. Keep each commit small and runnable. Message: `<card-id>: <what>`.
5. Run `make check` (Rust fmt + clippy + tests, Python ruff + pytest). It must pass.
6. Before geometry merges, run **both** worktree-selected `make dev-check` and
   `make acceptance` on the host (they execute in `Vorona-dev`). Acceptance runs
   release ignored tests and the complete 96-case production matrix on one CPU:
   symmetric 60s, random 90s. Preserve raw logs and inspect all failures; ordinary
   `make check` skips these numerical gates. `make acceptance` logs under the
   current worktree `runs/logs/acceptance-<UTC>-<pid>/` with isolated target path.
   Its zero exit allows ONLY the owner-accepted cylinder depth1.5/r0.5/seed3
   90s timeout, explicitly labeled incomplete, never passed. Any other acceptance
   failure, timeout or infrastructure error blocks merge; ignored-test failures
   remain failures, never waived by matrix success. Three superseded direct-fit
   research tests are explicitly feature-gated behind `c4-experiments` (see C4
   housekeeping evidence); default ignored gates retain the other regressions,
   and the full production-selector matrix remains mandatory. Report-only depth1/2
   geometric failures must be reported separately.
   A06 §9.6's six required cylinder/cone/vase smooth and symmetric 0.25-inch
   relief cases block merge on any failure or timeout. Report-only cases never
   block merge, but their failures and timeouts must be reported accurately.
   Owner STEP review: smooth accepted; relief pending the dihedral symmetry fix.
   A06 §8.9 gates rotation-exact representative copies only where a row count
   equals BOTH neighbours; report every freely solved transition row with no
   symmetry claim. Gated-row geometry/spacing/size errors must be ≤1e-6 inch.
   These C4 limits have NO timeout waiver. Preserve every deterministic start's
   report and per-case runtime. A05's sole historical waiver applies ONLY to
   `voronoi`, never A06. C3-C5 combined acceptance stays PENDING until C5
   adapters, clipped partials, back-gap, closure and owner STEP review exist.
7. Tick the card's checklist, add `## Agent notes` if anything deviated, open a PR.

No new dependency unless the card lists it, or you add it under `## Agent notes` with a reason.

## 6. Definition of done

- Every acceptance item on the card passes, `make check` is green.
- No TODOs left in code touched by the task (write them in `## Agent notes` instead).
- Public functions have a doc comment saying units and what can fail.
- A `GATE` card is only done when Jerry writes `Approved` under it.

## 7a. Rust runs in the dev container on this machine — never natively

On Jerry's Mac specifically, all Rust work (`core-test`, `cargo` anything, `make dev`,
`make check`) runs **inside the dev container** (container `Vorona-dev`, image `vstone-dev:latest`), not on the host.
Do not `brew install rust` / `rustup install` / run bare `cargo` on the host — if a
command needs a Rust toolchain and you're not already inside the container, use one
of these instead of installing anything:

```
make dev-image   # build the image (once, or after Dockerfile.dev changes)
make dev-check    # one-shot: pip install -e . + make check, inside the container
make dev-shell    # interactive shell inside the container, repo mounted at /src
```

`Dockerfile.dev` pins the exact toolchain from `rust-toolchain.toml` — if you bump one, bump the other in the same commit. `core/target` and
Cargo's registry are named Docker volumes (`vstone-cargo-target`,
`vstone-cargo-registry`), not the host's `core/target` — don't expect host-side
`core/target` contents to be reused by the container, and don't commit it (already
gitignored).

If `docker` or the container genuinely isn't available, say exactly that — the real
error, not a guess about "remote environment" or similar. Verify with `docker ps`
before claiming Docker itself is unavailable.

## 7. Commands

```
make check        # everything below
make core-test    # cd core && cargo fmt --check && cargo clippy -- -D warnings && cargo test
make py-test      # ruff check py && pytest -q
make dev          # maturin develop (builds the Rust extension into the Python env)
vstone run <config.toml>          # full run (after S7)
vstone-core <input.json>          # Rust-only run, prints output JSON (after C1)
```

## Publishing to the NAS

The NAS is never mounted. Publish only with `scripts/publish_review.sh`: acceptance runs automatically, owner-review folders with `--label`. Use key-only SSH over Tailscale via the owner-managed `vorona-nas` alias in `~/.ssh/config`, with BatchMode; destination is in `~/.config/vorona/review_target`. Never ask the owner to mount the NAS; never use passwords, mounts, SMB, or scp alternatives.
