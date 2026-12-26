# ADR-0002 · Multi-Family Voice Runtimes and Private Orchestrator

Status: Accepted (provisional — maintainer may revise after detailed read)

2026-12-26 · [Work queue](../../trackers/tasks.md) · [Evaluation plan](../evals/privacy.md)

Linked tasks: `M0-4 · Architecture & decision records`, `M3-1 · Model comparison`, `M3-2 · Pilot readiness`

## Context

The user wants frontier reasoning during a call, even with voice disabled. A private voice should handle overlap while the public voice needs reliable turn control. Neither role can grant authority. `daimond` remains the deterministic, zero-LLM Rust firewall and media switchboard (D0: deterministic policy kernel).

## Decision

### Three Rust ports (D6: Frontier Private Orchestrator)

- **`PrivateOrchestratorPort`:** Event-driven Frontier Private Orchestrator (Gemini/Neon, Claude, or GPT). Plans strategy, tracks labelled untrusted call updates, drafts candidate directives/facts/one-shot utterances. Tag proposals with `policy_revision`. Even at the same revision, discard superseded requests. Preserve caller origin through summaries. Require positive-only projection and explicit approval through `daimond` (E14: provenance taint & summary laundering; E21: stale Orchestrator proposals).
- **`PrivateVoicePort` (`V_priv`):** Optional audio front-end on `Bus U` that relays private voice to/from the principal and delegates reasoning to `PrivateOrchestratorPort`. In text-only mode, the console talks directly to `PrivateOrchestratorPort`.
- **`PublicVoicePort` (`V_pub`):** Produces candidate speech for `cyrano-out` only. Optimised for turn control, clear delivery, telephony compatibility, and safe stalling.

Use scripted Option 3 adapters in M1 (Offline contracts) and M2 (Browser demonstration). Inject delayed and malicious proposals for E14 (Provenance taint & summary laundering) and E21 (Stale Orchestrator proposals). Test Option 5 in M3 (Voice & telephony) through the same interfaces.

### Three voice families

**Documented** reflects the [December 2026 review](../../design/comparison.md). API parity, latency, billing and recovery in Cyrano remain unobserved.

| Family and candidate | M3 (Voice & telephony) priority | Documented features and limits to verify |
| --- | --- | --- |
| A · True full-duplex | Both candidates lack manual VAD. Test overlap and backchanneling. | Both restrict $0.02/min standby to WebRTC, excluding SIP and WebSockets. |
| A · `gemini-live-duplex-1` (v1beta) | Primary hands-free `V_priv` target with existing credits. Optional `V_pub` experiment given missing manual VAD and manual interruption. | Non-blocking tools with `SILENT`, `WHEN_IDLE` and `INTERRUPT` scheduling could reduce dead air during Orchestrator calls. Check the reported 15–20 s tool window, 60 s detached timeout and rejection of discrete mid-session text. English-optimised, SynthID, unsuitable for always-on use. $0.09/min active plus thinking tokens. |
| A · `gpt-live-1.2` | Interchangeable fallback and challenger. Lower priority without credits. | Client delegation, `session.instructions.append`, `session.commentary.append` (may paraphrase) and `session.thinking.append` (up to 500 tokens, no secrecy guarantee). $0.05/min active, two-hour SIP cap. |
| B · Turn-controlled live audio, `gemini-live-1` (GA) | Primary `V_pub` target and baseline `V_priv` fallback. | Manual VAD, interruption, 8 kHz telephony, silent text (`turn_complete=False`) and one-hour detached retention. Check `BidiGenerateContent` and Live Interactions separately. Approximate token equivalents of $0.005/min in and $0.018/min out. |
| C · Cascaded and scripted | Deterministic M1 (Offline contracts) to M2 (Browser demonstration) adapters, controlled verbatim TTS and degraded recovery (E17: provider session isolation). | Proposed STT + LLM + TTS cascade. Measure latency and amount pronunciation (E19: amount mishear & menu-bound approval). Only the scripted harness assumes determinism. |

### Per-call selection and rollout (`D4 = C: per-call coaching mode`)

- **M1 (Offline contracts) to M2 (Browser demonstration):** Scripted adapters + Text/PTT UX (zero paid keys required).
- **M3 (Voice & telephony):** Benchmark hands-free full-duplex (`gemini-live-duplex-1` primary `V_priv`, `gpt-live-1.2` optional challenger/fallback) alongside `gemini-live-1` (`V_pub`) and Cascaded fallback. Enable persistent hands-free by default only once M3 (Voice & telephony) demonstrates clear UX/barge-in benefit and acceptable safety under `E08 (Speech as action)`, `E12 (Incremental commitment prefix)`, `E15 (Reverse acoustic injection)`, `E16 (Private playback bleed)`, `E17 (Provider session isolation)`, and `E24 (Context changes during speech)`.
- **Cost posture:** Exclude government and high-stakes legal or financial calls (O1: government & high-stakes exclusion). Short low-stakes pilot calls (~3–10 min) are not blocked by idle-cost differences (though gross costs before credits are still measured across 10/30/60-min workloads). Adding long or high-stakes calls later could justify higher rates. Note that adding a second voice vendor (`gpt-live-1.2`) adds a **second data processor** requiring consent review (`E25: consent & processing boundary`).

## Alternatives

- Excluding Gemini Duplex would discard a promising async tool path. Selecting GPT Live exclusively would retain the same manual VAD and standby limits.
- Selecting by standby price alone ignores active time and token billing. Thirty minutes of standby costs $0.60 versus an illustrative $0.258 for 30 minutes in and six out on `gemini-live-1`.
- A voice-only adviser couples reasoning availability to the audio session and removes direct text access.

## Consequences

Provider switching adds recovery paths and potentially another processor (V8: multiple processor consent). Apply bounded tool deadlines and discard late responses. Test whether scheduled tool responses can carry unsolicited updates without filler. Do not assume a common provider timeout or support for arbitrary text injection.

## Verification

**M3-1 · Model comparison** uses identical invented scenarios for shallow Option 3, Option 3 with interruptible background reasoning and Option 5 with a dedicated Frontier Private Orchestrator. Hold public voice and permissions fixed while comparing coaching. Then vary adapters independently. Record negotiation outcomes, update fidelity, barge-in, latency, recovery and gross cost before credits. Include E08 (Speech as action), E09 (Hold & transfer), E12 (Incremental commitment prefix), E14 (Provenance taint & summary laundering), E15 (Reverse acoustic injection), E16 (Private playback bleed), E17 (Provider session isolation), E21 (Stale Orchestrator proposals), E24 (Context changes during speech), E25 (Consent & processing boundary), and E26 (Revocation & retention).

## Reversal Criteria

Keep text/PTT as the default absent a clear hands-free benefit. Demote candidates with unreliable updates, unacceptable disconnects (E17: provider session isolation) or unsafe public playback (E08: speech as action; E12: incremental commitment prefix; E24: context changes during speech). Apply [ADR-0001 (Information isolation)](0001-information-isolation.md) independently of provider choice.
