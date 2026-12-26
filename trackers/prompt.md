# Handoff · TB-1 (M1-1) & Component CI in PR Review — Next: #3 (M1-2)

Status: Accepted (provisional — maintainer may revise after detailed read)

## GitHub workflow (formalised)

- Never push directly to `main`; use feature branches (`docs/...`, `feat/...`, `fix/...`) linked to GitHub Issues (`Closes #N` / `Refs #N`) and reviewed via PRs.
- Stacked PRs ready for review: `docs/m0-architecture-and-adrs` (Closes `#1`) → `feat/tb1-daimond-replay-and-ci` (Closes `#2`, Refs `#3`, `#7`).
- PR CI (`.github/workflows/ci.yml`) runs strictly zero-cost offline component jobs (`docs-and-fixtures`, `component-daimond-core`, `component-daimond-ports`) plus `platform-integration-mocked` (`daimond-replay` E01 v2 + artifact upload). Periodic signed live-model eval runs are tracked in `#7` (post-pipeline).
- Open issue map: `#1` M0 · `#2` TB-1/M1-1 · `#3` TB-1/M1-2 · `#4` TB-2/M2 · `#5` TB-3/TB-4 (incl. WhatsApp Desktop grandparents pilot) · `#6` TB-5/M3-2/M4-1 · `#7` periodic signed eval artifacts · `#8` FX-1 Blood watchlist.

## Resume here (recommended in a fresh session)

1. Read [AGENTS.md](../AGENTS.md), [README.md](../README.md), [status.md](status.md), [tasks.md](tasks.md), [decisions.md](decisions.md), [variables.md](variables.md), and [tracer-bullet-plan.md](../docs/tracer-bullet-plan.md). Check `git status -sb`, `gh pr list`, and `gh issue list`.
2. Start **`M1-2 · Authority and cancellation (TB-1)` (`#3`)** on a new branch stacked on `feat/tb1-daimond-replay-and-ci` (or branched from `main` once the stacked PRs merge): add dedicated offline fixtures for `E02`, `E03`, `E05–E08`, `E11–E14`, `E19–E24`, `E26`, and `E27`, wire one-shot exact utterance execution (`D2 = B`), and run **Sol 6.2** (`codex exec -m gpt-6.2-sol`) verification over `crates/`.
3. Then move to **`TB-2` (`#4`, `M2-1 · Browser call` / `M2-2 · Recovery and measurement`)**.

## Exact checks observed (`2026-12-26`)

- WSL Rust toolchain upgraded cleanly: `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)` (previous `1.82.0` failed on transitive `chacha20 v0.10.2` edition 2024).
- `cargo test --workspace` → **12 passed, 0 failed** (9 in `daimond-core` incl. 2 `proptest` suites, 3 in `daimond-replay`), 0 compiler warnings.
- `cargo run -p daimond-replay -- --fixture docs/evals/refund-pair.json` → **ALL PASS**:
  - `E01_honest_paired_run`: `PASS (equal=true, pub_rev_a=2, pub_rev_b=2)`
  - `control_changed_authority`: `PASS`
  - `control_identical_but_wrong`: `PASS (traces equal=true, independent oracle failed BOTH variants)`
  - `control_missing_capture`: `PASS`
  - `control_seeded_canary_all_6_points`: `PASS (6/6 capture points detected)`
- `cargo run --quiet -p daimond-replay -- --export-schemas | python3 -m json.tool` → `SCHEMA_JSON_OK`.
- Remaining gaps: `E02–E27` dedicated scenario fixtures not yet built (`M1-2`), no LiveKit/browser runtime (`TB-2`), no live provider benchmarks (`TB-3`), no WhatsApp loopback pilot (`TB-4`), and `V7–V11` legal/channel questions remain open ahead of `M3-2 · Pilot readiness`. Real calls, paid experiments, pushing, and deployment require explicit maintainer scope.
