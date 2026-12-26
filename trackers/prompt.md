# Handoff · M0 Accepted (Provisional), Starting TB-1 (M1-1)

Status: Accepted (provisional — maintainer may revise after detailed read)

The M0 architecture, ADRs (`D0–D8`), multi-channel model (`ExternalChannelPort`), eval plan (`E01` v2, `E01b`, `E02–E27`), and [tracer bullet plan](../docs/tracer-bullet-plan.md) are provisionally accepted. Both attributed drafts (`design/drafts/gpt.md` at `b70b86a`, `design/drafts/gemini.md` at `4399775`) remain untouched.

## Resume here

1. Read [AGENTS.md](../AGENTS.md), [README](../README.md), [status](status.md) and [tasks](tasks.md). Check the branch, working tree and upstream again.
2. Review [M0-3 · Convergence](../design/comparison.md) alongside the [architecture](../docs/architecture.md), [decision register](decisions.md) and [open variables](variables.md).
3. `M0-4 · Architecture & decision records` is accepted provisionally; revisit any detail the maintainer flags after reading.

## Active work (`TB-1`)

Build **M1-1 · Replay runner** (`TB-1`) with a Rust workspace (`crates/daimond-core`, `crates/daimond-ports`, `crates/daimond-replay`). Keep LiveKit, databases, Redis, SIP and paid keys out of M1.

## Checks and remaining gaps

- `git status -sb`, `git branch -vv` and `git rev-list --left-right --count HEAD...@{u}` showed zero divergence. `git ls-remote origin refs/heads/main` failed DNS resolution. GitHub Compare confirmed identical revisions for `4399775` and remote `main`.
- `python3 -m json.tool docs/evals/refund-pair.json` and `git diff --check` passed. `git diff --exit-code HEAD -- AGENTS.md README.md docs/requirements.md design/README.md design/drafts/{gpt,gemini}.md` confirmed the protected files were unchanged. The fixture retained its incoming v2 contents.
- An inline Python scan checked all 12 paths for relative links, whitespace, forbidden characters and tags, status, task titles, decision and variable IDs, eval coverage, ADR sections, table widths, fixture keys and Mermaid fence and label structure. No Mermaid renderer was available. Rendering remains unverified.
- Earlier WSL observation recorded `rustc 1.82.0` and `cargo 1.82.0`. No build, runtime, receiver test or provider benchmark has run. Provider details come from the earlier documentation review. Exact source snapshots remain pending.
- Resolve V7 and V8 before pilot clearance in M3-2 · Pilot readiness (E25). Real calls, paid experiments and deployment require explicit maintainer scope.
