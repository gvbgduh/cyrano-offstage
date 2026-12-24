# Cyrano · Status and milestones

**M0 · Design and evidence** is in progress. The public repository has a brief, the GPT proposal, an evaluation plan and an input fixture. No implementation, approved ADR, deployment or provider validation yet.

| Milestone | Exit evidence | State |
| --- | --- | --- |
| M0 · Design and evidence | Independent takes compared, risks assigned, decisions or explicit experiments agreed | In progress |
| M1 · Offline contracts | Scripted replay, negative controls and reproducible failure traces | Planned |
| M2 · Browser demonstration | Two isolated clients, private steering, interruption, takeover and recovery with receiver evidence | Planned |
| M3 · Voice and telephony | Provider comparison, disclosure review and authorised test route with measured costs | Planned |
| M4 · Deployment parity | Same workload on local, AWS and GCP with recovery and teardown instructions | Planned |

## Open risks

| Risk | Next evidence |
| --- | --- |
| Private intent leaks through ordinary words or timing | Paired offers and a deliberate leak control |
| Authority persists in queued speech or retries | Late receipts, revoked approval and receiver capture |
| Caller text is trusted after summarisation | Track provenance through private advice and replay |
| Continuous private audio costs more than expected | Compare idle, push-to-talk and overlap workloads |
| A platform restart causes two workers to speak | Force ownership loss, measure silence and duplicates |
| A real call starts processing before consent or disclosure | Resolve handling with the maintainer before live use |

The maintainer chooses the architecture. Options 3 and 5 are the priority comparison. The daemon name is settled. Its process boundary, model selection, media stack and cloud services are open.

[Next tasks](tasks.md) · [Session handoff](prompt.md)
