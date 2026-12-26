# Cyrano Tracer Bullet Plan

Status: Accepted (provisional — maintainer may revise after detailed read)

Links: [Architecture](architecture.md) · [Decisions](../trackers/decisions.md) · [Open variables](../trackers/variables.md) · [Work queue](../trackers/tasks.md) · [Evaluation plan](evals/privacy.md)

## Why Tracer Bullets?

From *The Pragmatic Programmer*: fire a lean vertical shot straight through every architectural layer early so real code connects end-to-end before thickening any individual layer.

- **Do not cut core abstractions:** `daimond-core` (pure reducer, positive-only projection, three separate permissions, `execution_recheck`), `daimond-ports` (full trait hierarchy including `ExternalChannelPort`), and `cyrano-out` egress fencing stay intact from day one.
- **Keep concrete implementations lean:** start with scripted adapters, in-memory ledgers, and simple desktop loopback before investing in SIP carriers, meeting bots, or cloud HA.

## Vertical Slices (`TB-1` to `TB-5`)

| Slice | Linked tasks | End-to-end path wired | Validation gained |
| --- | --- | --- | --- |
| **TB-1 · Offline End-to-End Skeleton** | `M1-1 · Replay runner`, `M1-2 · Authority and cancellation` | Rust workspace (`daimond-core` + `daimond-ports` + `daimond-replay`) with full trait hierarchy (`ExternalChannelPort` + category profiles, `PublicVoicePort`, `PrivateVoicePort`, `PrivateOrchestratorPort`, `EgressMuxPort`, `LedgerStorePort`), `serde(deny_unknown_fields)`, `schemars` JSON Schema export, and `proptest` stateful tests | Proves `E01` v2 paired replay, independent permitted-output oracle, canary detection across all 6 capture points, identical-but-wrong negative control, missing-capture failure, and (in `M1-2`) `E02–E27` offline contracts |
| **TB-2 · Local Two-Tab Browser Call** | `M2-1 · Browser call`, `M2-2 · Recovery and measurement` | Lean Rust `daimond` daemon + LiveKit two-room isolation (`Bus P` / `Bus U`) + Rust `cyrano-out` mux + minimal TypeScript Shadow Console (chat, Redaction Diff, 1-tap Approve, Stop/Takeover) + browser Support tab (`SyntheticChannel`) | Proves real browser mic isolation (`E04`), frame-level takeover/flush (`E05`, `E16`), acoustic echo handling (`E15`), obsolete-epoch fencing (`E22`), and real switchover latency (`V4`) |
| **TB-3 · Live AI Shadow Brain + Voice in Browser** | `M3-1 · Model comparison` (first live run) | Real Frontier Private Orchestrator (`PrivateOrchestratorPort`, e.g. Gemini/Neon) + `gemini-live-1` (`PublicVoicePort`) + `gemini-live-duplex-1` (`PrivateVoicePort` WebRTC + async non-blocking tools) behind the two-tab browser demo | Tests `V1–V3`, `V5`, natural shadow-stalling, coaching overlap, and gross cost before credits with zero carrier or app friction |
| **TB-4 · First Real-World Family Pilot (WhatsApp Grandparents Call)** | `M3-1b · WhatsApp family pilot` | `LocalAudioLoopbackChannel` (`MessagingVoiceChannel : ExternalChannelPort`) bridging `Bus P` to an OS virtual audio device (VB-Cable on Windows or PipeWire virtual sink/source on Linux) into WhatsApp Desktop, with explicit upfront family consent | Validates real human overlap, interruptions, shadow coaching, and room acoustics on a friendly, zero-ToS-hack, zero-SIP-setup WhatsApp call with the kids' grandparents |
| **TB-5 · Channel Family Expansion & Low-Stakes Public Pilots** | `M3-2 · Pilot readiness`, `M4-1 · Portable deployment` | Official SDK/API adapters behind `ExternalChannelPort`: `LiveKitSipChannel` (AU Crazytel telephony, `V6`), official `WhatsAppBusinessChannel` / `TelegramVoiceChannel` (`V10`), and `MeetingChannel` (Google Meet / Zoom with multi-party attribution `V11`, `E18`, and chat-text gating `E27`); resolve `V7–V9` legal/consent gates; verify AWS/GCP parity | Proves multi-channel portability without changing `daimond-core`, clears low-stakes public pilot scope (excluding `O1` government and high-stakes calls), and completes local/AWS/GCP recovery parity |

## Rules Across Every Slice

- Every real call, paid model run, and cloud deployment requires explicit maintainer scope (`AGENTS.md`).
- WhatsApp Desktop loopback (`TB-4`) uses standard OS audio routing only — never unofficial client patching or protocol spoofing.
- `FX-1 · Blood language evaluation & optional core rewrite` (`O3`) remains strictly off the `TB-1`–`TB-5` critical path.
