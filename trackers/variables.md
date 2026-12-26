# Open variables and scope limits

[Decisions](decisions.md) set direction. The following [experiments](../docs/evals/privacy.md) and reviews remain pending. Provider documentation supplies hypotheses. No runtime results have been observed.

## Runtime questions

| ID | Evidence needed | Work |
| --- | --- | --- |
| V1 · Unsolicited updates | Can `gemini-live-duplex-1` deliver fresh updates through `SILENT`, `WHEN_IDLE` and `INTERRUPT` tool responses? Measure filler, missed updates and timeouts (E21). | M3-1 · Model comparison |
| V2 · Premature commitments | Both full-duplex candidates lack manual VAD. Measure affirmative audio that escapes before cutoff (E08, E12, E24). | M3-1 · Model comparison |
| V3 · API parity | Check `gemini-live-1` manual VAD, silent text, retention and compression separately on `BidiGenerateContent` and Live Interactions (E17, E26). | M3-1 · Model comparison |
| V4 · Media latency and echo | Measure p50/p95 switchover and framing against the 20–60 ms framing estimate. Test echo cancellation and headset removal (E05, E15, E16). | M2-1 · Browser call and M2-2 · Recovery and measurement |
| V5 · Pickup | Count false wakes and clipped greetings with local Silero VAD under hold music (E09). | M2-2 · Recovery and measurement and M3-1 · Model comparison |
| V6 · Australian SIP | Verify Crazytel 1800 pricing, G.711 A-law/μ-law, RFC 4733 DTMF and From/PAI handling before choosing a route. | M3-2 · Pilot readiness |
| V10 · Chat & meeting channel feasibility / ToS | Compare WhatsApp Business Calling API vs OS virtual audio loopback for `TB-4`, Telegram MTProto/`tgcalls`, WeChat closed ecosystem constraints, and Meet/Zoom bot SDKs. | TB-4 / TB-5, M3-2 · Pilot readiness |
| V11 · Multi-party speaker attribution & join disclosure | Handle dynamic participant joins/leaves, speaker identification, and AI disclosure in group WhatsApp calls, Google Meet, and Zoom (E18). | TB-5, M3-2 · Pilot readiness |

## M3-2 · Pilot readiness

Resolve these questions before pilot clearance. A synthetic test cannot establish legal permission.

| ID | Open review |
| --- | --- |
| V7 · Pickup and consent | Review NSW Surveillance Devices Act 2007 s 7 applicability. How can pickup and transfer be detected without sending audio to cloud AI before policy permits processing (E25)? |
| V8 · Multiple processors | Which disclosure and consent flow covers every voice and reasoning processor, including failover (E25)? |
| V9 · Retention and deletion | Define expiry, key handling and deletion for opt-in encrypted `private_ledger` data and provider caches. Start with audio and transcript recording off (E26). |

## Outside current scope

| ID | Boundary or trigger |
| --- | --- |
| O1 · Government and high-stakes legal or financial calls | Exclude from initial pilots. Require a separate ADR, consent and legal review and D1 = A before expansion. Higher stakes may justify higher rates. |
| O2 · Payments and identity | Exclude real payments, KYC checks and irreversible account changes from M1–M3. |
| O3 · FX-1 · Blood language evaluation & optional core rewrite | [Blood](https://github.com/anomalyco/blood) is pre-alpha with memory-safety checker gaps and unaudited TLS/crypto. Revisit only after maturity, verified checks and audit. Never blocks Rust delivery in M1–M4. |
| O4 · Single-room ACLs | Compare LiveKit `TrackPermission` only if two rooms miss latency or operational targets. |
| O5 · Multi-tenant or multi-region availability | M4 targets single-user parity locally and on AWS and GCP. Defer production scaling. |
| O6 · Multilingual coaching | Evaluate non-English full-duplex quality separately. The review describes `gemini-live-duplex-1` as English-optimised. |

[Status](status.md) · [Tasks](tasks.md) · [Handoff](prompt.md)
