# Handoff · TB-1 (M1-1) Complete — Next: M1-2 & TB-2

Status: Accepted (provisional — maintainer may revise after detailed read)

M0 (`1968889`) and `TB-1` / `M1-1 · Replay runner` are implemented and committed **locally on `main`** (not pushed yet — maintainer will inspect before pushing). Both attributed drafts (`design/drafts/gpt.md` at `b70b86a`, `design/drafts/gemini.md` at `4399775`) remain untouched.

## Resume here (recommended in a fresh session)

1. Read [AGENTS.md](../AGENTS.md), [README.md](../README.md), [status.md](status.md), [tasks.md](tasks.md), [decisions.md](decisions.md), [variables.md](variables.md), and [tracer-bullet-plan.md](../docs/tracer-bullet-plan.md). Check `git status -sb` and `git log --oneline -n 5`.
2. Start **`M1-2 · Authority and cancellation (TB-1)`**: expand offline replay & test fixtures across `E02`, `E03`, `E05–E08`, `E11–E14`, `E19–E24`, `E26`, and `E27` (plus one-shot exact utterance execution path for `D2 = B`), and run **Sol 6.2** (`codex exec -m gpt-6.2-sol`) verification over `crates/`.
3. Then move to **`TB-2` (`M2-1 · Browser call` / `M2-2 · Recovery and measurement`)**: minimal Rust daemon + LiveKit two-room (`Bus P` / `Bus U`) + Rust `cyrano-out` egress mux + TypeScript Shadow Console + browser Support tab (`SyntheticChannel`).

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
