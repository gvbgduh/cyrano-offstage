# Decision register

Status: Accepted (provisional — maintainer may revise after detailed read)

D0 is the locked baseline. D1–D8 are provisionally accepted (revisable after detailed maintainer read). The [comparison](../design/comparison.md) preserves dissent and the ADRs define verification and reversal criteria.

| ID | Direction | Boundary | Record |
| --- | --- | --- | --- |
| D0 | Deterministic policy | `daimond` is the zero-LLM Rust firewall, pure reducer and authoritative media switchboard. Models propose only. | [ADR-0001](../docs/adr/0001-information-isolation.md) |
| D1 = B | Natural routine speech | Script M1–M2. For short low-stakes M3 pilots, latch constrained mode on offers, use manual VAD where supported and gate egress at `cyrano-out`. Exclude government and high-stakes legal or financial calls (O1). Revert to A for unacceptable misses or high stakes. | [ADR-0001](../docs/adr/0001-information-isolation.md) |
| D2 = B | Three permissions | M1 starts with structured facts and single-use actions or DTMF bound to interaction and menu state. Keep fact origin separate from disclosure approval. Add one-shot verbatim TTS without reusable public context. | [ADR-0001](../docs/adr/0001-information-isolation.md) |
| D3 = A | Authorised content isolation with measured timing exposure | Independent E01 oracle and identical-but-wrong control. Measure E01b and E10. Private-only events never advance public-visible `policy_revision`. | [ADR-0001](../docs/adr/0001-information-isolation.md) |
| D4 = C | Per-call coaching | Text/PTT first. In M3 test `gemini-live-duplex-1` first for hands-free `V_priv`, `gpt-live-1.2` as challenger and `gemini-live-1` first for `V_pub`. Retain cascaded and scripted fallback. | [ADR-0002](../docs/adr/0002-voice-runtimes.md) |
| D5 = B | Stay in the Shadow | Stall on offers, surprises or ambiguity. Continue pre-authorised low-risk steps. Takeover is voluntary or a critical fallback. Fail closed on broken state, uncertain execution or refused or uncertain consent. | [ADR-0001](../docs/adr/0001-information-isolation.md) |
| D6 | Frontier Private Orchestrator | Event-driven reasoning via text or optional `V_priv`. Check origin, `policy_revision` and request freshness. Require positive-only projection and explicit approval (E14, E21). | [ADR-0002](../docs/adr/0002-voice-runtimes.md) |
| D7 | Rust and TypeScript | Two LiveKit rooms, one-way monitor, Rust `cyrano-out` with epoch fencing and fresh capture, TypeScript console. Blood stays on watch (O3). | [ADR-0003](../docs/adr/0003-media-isolation.md) |
| D8 | Multi-channel transport hierarchy | Shared `ExternalChannelPort` + `ChannelCapabilities` covering Telephony (SIP/mobile), Messaging Voice Apps (WhatsApp, Telegram, WeChat?), Meeting Apps (Google Meet, Zoom) and Synthetic/Loopback. WhatsApp desktop loopback is the first real-world family pilot (`TB-4`). Companion chat text gated by `E27`. | [architecture.md](../docs/architecture.md) · [ADR-0003](../docs/adr/0003-media-isolation.md) · [tracer-bullet-plan.md](../docs/tracer-bullet-plan.md) |

[Architecture](../docs/architecture.md) · [Variables](variables.md) · [Tasks](tasks.md) · [Status](status.md) · [Handoff](prompt.md)
