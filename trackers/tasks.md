# Work queue

Read the [status](status.md) and [handoff](prompt.md) before changing scope. Update the state and link evidence when completing a task.

| ID and title | State | Owner | Done when |
| --- | --- | --- | --- |
| M0-1 · Product brief and first take | Done | GPT | [Brief](../docs/requirements.md), [proposal](../design/drafts/gpt.md) and [eval plan](../docs/evals/privacy.md) available |
| M0-2 · Independent challenge | Next | Gemini | Own draft compares all five approaches, tests 3 versus 5, attacks one assumption and proposes a discriminating experiment |
| M0-3 · Convergence | Waiting for both drafts | Maintainer's orchestrator | One comparison links both revisions, dissent, evidence gaps, proposed resolutions and owner questions |
| M0-4 · Decision records | Pending synthesis | Design editor | One record per ready question, with alternatives, evidence, reversal criteria and explicit decision state |
| M1-1 · Replay runner | Planned | Implementation | One offline command replays E01, detects seeded leaks, fails on missing captures and reports the first difference |
| M1-2 · Authority and cancellation | Planned | Implementation | E02, E03, E06 and E08 cover invalid input, stale results and spoken commitments |
| M2-1 · Browser call | Planned | Media | Two independent clients with voice, text, directional monitoring and a principal-only inspector. E04 and E05 pass |
| M2-2 · Recovery and measurement | Planned | Media | E07 and E09–E11 report reconnect, pickup, timing and playback tails on synthetic calls |
| M3-1 · Model comparison | Planned | Evaluation | Report cost, latency and task outcomes across asymmetric, on-demand and baseline profiles |
| M3-2 · Pilot readiness | Planned | Maintainer | Resolve disclosure, retention and explicit pilot scope before testing carrier routing, IVR and transfers |
| M4-1 · Portable deployment | Planned | Infrastructure | Reproduce the same scenario locally and on both clouds with teardown and cost evidence |
