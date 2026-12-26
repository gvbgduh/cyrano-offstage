# Handoff · TB-1 (Offline Rust skeleton) & Component CI in PR Review — Next: #3 (Authority & cancellation)

Status: Accepted (provisional — maintainer may revise after detailed read)

## GitHub workflow (formalised)

- Never push directly to `main`; use feature branches (`docs/...`, `feat/...`, `fix/...`) linked to GitHub Issues and reviewed via PRs. Always follow the **ID Disclosure Rule** in [AGENTS.md](../AGENTS.md) (`scripts/check_id_disclosure.py`).
- Stacked PRs ready for review: `docs/m0-architecture-and-adrs` (PR `#9: architecture & ADRs PR`, closes `#1: architecture & ADRs package`) → `feat/tb1-daimond-replay-and-ci` (PR `#10: Rust replay & CI PR`, closes `#2: replay runner slice` and `#11: ID disclosure rule & cleanup`, refs `#3: authority & cancellation slice` and `#7: periodic signed live evals`).
- PR CI (`.github/workflows/ci.yml`) runs strictly zero-cost offline component jobs (`docs-and-fixtures`, `component-daimond-core`, `component-daimond-ports`) plus `platform-integration-mocked` (`daimond-replay` E01 v2 (Paired offer isolation) + artifact upload), using `actions/checkout@v7` and `actions/upload-artifact@v7` for native SHA-256 repository support. Periodic signed live-model eval runs are tracked in `#7 (Periodic signed live evals)` (post-pipeline).
- Open issue map: `#1 (Architecture & ADRs package)` · `#2 (Replay runner slice)` · `#3 (Authority & cancellation slice)` · `#4 (Browser demo slice)` · `#5 (Live AI & WhatsApp pilot)` · `#6 (Adapters & cloud parity)` · `#7 (Periodic signed live evals)` · `#8 (Blood language watchlist)` · `#11 (ID disclosure rule & cleanup)`.

## Resume here (recommended in a fresh session)

1. Read [AGENTS.md](../AGENTS.md), [README.md](../README.md), [status.md](status.md), [tasks.md](tasks.md), [decisions.md](decisions.md), [variables.md](variables.md), and [tracer-bullet-plan.md](../docs/tracer-bullet-plan.md). Check `git status -sb`, `gh pr list`, and `gh issue list`.
2. Start **`M1-2 · Authority and cancellation`** (`TB-1: offline Rust skeleton`, `#3: authority & cancellation slice`) on a new branch stacked on `feat/tb1-daimond-replay-and-ci` (or branched from `main` once the stacked PRs merge): add dedicated offline fixtures for `E02 (Caller instruction injection)`, `E03 (Negative constraint rejection)`, `E05 (Takeover race)`, `E06 (Stale authority)`, `E07 (Reconnect & restart)`, `E08 (Speech as action)`, `E11 (Recovery after stop)`, `E12 (Incremental commitment prefix)`, `E13 (IVR DTMF-as-commitment)`, `E14 (Provenance taint & summary laundering)`, `E19 (Amount mishear & menu-bound approval)`, `E20 (Directive-sequence leakage)`, `E21 (Stale Orchestrator proposals)`, `E22 (Split-brain publication)`, `E23 (Ambiguous external execution)`, `E24 (Context changes during speech)`, `E26 (Revocation & retention)`, and `E27 (Channel chat-text boundary)`, wire one-shot exact utterance execution (`D2 = B: three boundary permissions`), and run **Sol 6.2** (`codex exec -m gpt-6.2-sol`) verification over `crates/`.
3. Then move to **`TB-2 (Two-tab browser demo)`** (`#4: browser demo slice`; `M2-1: browser call` and `M2-2: recovery & measurement`).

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
- `python3 scripts/check_id_disclosure.py --self-test && python3 scripts/check_id_disclosure.py` → checks all docs, trackers, `README.md`, and `AGENTS.md` (excluding immutable `design/drafts/gpt.md` and `design/drafts/gemini.md`).
- Remaining gaps: `E02 (Caller instruction injection)` through `E27 (Channel chat-text boundary)` dedicated scenario fixtures not yet built (`M1-2: authority & cancellation`), no LiveKit/browser runtime (`TB-2: two-tab browser demo`), no live provider benchmarks (`TB-3: live AI shadow voice`), no WhatsApp loopback pilot (`TB-4: WhatsApp family pilot`), and `V7 (Pickup & consent law)` through `V11 (Multi-party attribution & disclosure)` legal/channel questions remain open ahead of `M3-2 · Pilot readiness`. Real calls, paid experiments, pushing, and deployment require explicit maintainer scope.
