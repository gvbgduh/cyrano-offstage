# Cyrano · Status and milestones

**M0 · Design and evidence is Accepted (provisional — revisable after detailed read).** The [comparison](../design/comparison.md), [architecture](../docs/architecture.md), [tracer bullet plan](../docs/tracer-bullet-plan.md), three ADRs and [evaluation plan](../docs/evals/privacy.md) set the baseline including `D8` multi-channel adapters (`ExternalChannelPort`). No runner, browser demo, provider benchmark or deployment exists yet.

| Milestone | Exit evidence | State |
| --- | --- | --- |
| M0 · Design and evidence | Independent takes compared, risks assigned, decisions or explicit experiments agreed | Accepted (provisional) |
| M1 · Offline contracts | Scripted Rust replay, negative/identical-but-wrong controls and reproducible failure traces (`TB-1`) | Next (`M1-1 · Replay runner`) |
| M2 · Browser demonstration | Two isolated LiveKit rooms, Rust `cyrano-out` mux, TypeScript console, private steering, interruption, takeover and recovery with receiver evidence | Planned |
| M3 · Voice and telephony | Multi-family provider comparison (`gemini-live-1`, `gemini-live-duplex-1`, `gpt-live-1.2`, cascaded) + Frontier Private Orchestrator, disclosure review and low-stakes pilot route with gross costs | Planned |
| M4 · Deployment parity | Same workload on local, AWS and GCP with recovery and teardown instructions | Planned |

## Open risks

| Risk | Next evidence |
| --- | --- |
| Private intent leaks through ordinary words, directive sequences or timing | Paired offers (`E01` v2 + independent oracle), `E01b`, `E10`, `E20` |
| Authority persists in queued speech, retries or stale menu contexts | Late receipts, revoked approval, `E19` menu-generation binding, receiver capture |
| Caller text is trusted after Private Orchestrator summarisation | Separate origin vs disclosure approval (`E14`, `E21`) through replay |
| Inbound detector misses or mid-playback context flips under `D1 = B` | `E08`, `E12`, `E24` offline and M3 low-stakes pilot measurements |
| Ambiguous external execution causes blind retries after crash | `E23` crash-after-send reconciliation tests |
| Continuous private audio or dual-provider usage alters cost/consent | M3-1 · Model comparison measures gross costs before credits (V8, O1) |
| A platform restart causes two workers to speak over live sockets | `E22` transport-level `worker_epoch` fencing at `cyrano-out` |
| A real call streams audio to cloud AI before pickup/consent policy allows | Resolve `E25` pickup-detection bootstrap with maintainer before clearance in M3-2 · Pilot readiness |

[Decisions](decisions.md) · [Open variables](variables.md) · [Next tasks](tasks.md) · [Session handoff](prompt.md)
