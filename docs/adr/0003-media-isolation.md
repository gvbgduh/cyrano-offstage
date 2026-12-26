# ADR-0003 · Media Isolation, Egress Mux, and Core Implementation Stack

Status: Accepted (provisional — maintainer may revise after detailed read)

2026-12-26 · [Work queue](../../trackers/tasks.md) · [Evaluation plan](../evals/privacy.md)

Linked tasks: `M0-4 · Architecture & decision records`, `M1-1 · Replay runner`, `M2-1 · Browser call`, `M2-2 · Recovery and measurement`, `M4-1 · Portable deployment`, `FX-1 · Blood language evaluation & optional core rewrite`

## Context

D7 (Rust core & TypeScript console) requires observable media isolation. Test the following properties at the receiver and at the publication boundary.

1. Support cannot subscribe to, hear, or capture private microphone audio or `V_priv` coaching (`E04: mic isolation`).
2. Stopping speech or taking over bypasses all models, leaks zero pre-takeover mic buffers, and fails closed if acknowledgements time out (`E05: takeover race`; `E11: recovery after stop`).
3. Speakerphone acoustics cannot silently turn caller audio into authenticated user intent (`E15: reverse acoustic injection`) or leak `V_priv` whispers onto the public call during takeover (`E16: private playback bleed`).
4. A crashed or partitioned worker retaining an open media socket cannot speak simultaneously with its successor (`E22: split-brain publication`).
5. The implementation stack enforces strict boundary typing and supports deterministic property testing in M1 (Offline contracts) plus measurable 10–20 ms audio framing in M2 (Browser demonstration) without forcing a mid-project rewrite.

## Decision

### 1. Two Isolated Media Domains + Authoritative `cyrano-out` Egress Mux

- **`Bus P` (Public Room):** Support leg + single `daimond`-owned `cyrano-out` egress publisher. `V_pub` has **zero direct publication credentials** to `Bus P`. Under **`D8 (Multi-channel transport hierarchy)`**, telephony (`TelephonyChannel`), messaging voice apps (`MessagingVoiceChannel` — WhatsApp, Telegram, WeChat?), meeting apps (`MeetingChannel` — Google Meet, Zoom), and synthetic/loopback peers (`SyntheticChannel`, `LocalAudioLoopbackChannel`) all plug into `Bus P` behind the shared `ExternalChannelPort` trait and `ChannelCapabilities` without changing `daimond-core`.
- **`Bus U` (Private Room):** Principal mic + `V_priv`, plus a strictly **one-way, ducked (~12 dB)** monitor feed from `Bus P`.
- **M1 (Offline contracts):** Simulated in-process media gate inside the offline replay runner (no LiveKit, DB, Redis, or SIP dependencies yet).
- **M2 (Browser demonstration) and later:** LiveKit two-room topology with Rust `cyrano-out` publishing a stable Support track ID. Preserve independent receiver-side measurement evidence so a stable track ID cannot mask source transitions. Defer a full single-room ACL alternative unless the two-room baseline demonstrates a measurable latency or operational failure.

### 2. Frame Provenance, Two-Condition Takeover, and Acoustic Guards

At source creation, attach **internal-only** metadata to every candidate egress frame (exclude from public wire metadata and inspect in E01: paired offer isolation):

`(call_id, worker_epoch, speaker_generation, capture_id, seq, authority_revision)`

A `speaker_generation` integer alone is insufficient if stale pre-takeover frames are tagged upon dequeue. Safe takeover requires **two independent conditions**:

1. The prior speaker source is revoked and locally drained (`FLUSH_ACK` received. **fail closed / stay muted** on timeout).
2. The new mic `capture_id` began capturing **strictly after** explicit UI public-publication authorisation.

During takeover, suppress `V_priv` audio, drain private playback, and default the private console to **text-only** (`E16: private playback bleed`). Never treat browser-reported headphones as certified physical isolation, and never treat microphone origin as authenticated intent (`E15: reverse acoustic injection`). Handback runs the exact inverse handshake (`mute user -> flush -> bump speaker_generation -> grant V_pub lease`).

### 3. Transport-Level Split-Brain Fencing (`E22: split-brain publication`)

Database ownership leases only stop cooperative workers. A zombie worker that loses DB access can still push frames over an already-open media socket. `cyrano-out` (the egress publisher) **independently rejects obsolete `worker_epoch` frames** regardless of the former worker's state.

### 4. Core Implementation Stack — Rust + TypeScript

- **Core & Media (`daimond`, M1 (Offline contracts) replay, M2 (Browser demonstration) LiveKit `cyrano-out` mux, local Silero VAD):** **Rust** (observed WSL toolchain on `2026-12-26`: `rustc 1.101.0` / `cargo 1.101.0`, upgraded from `1.82.0` for edition 2024 transitive crate compatibility).
  - Compile-time separation of public vs private types, exhaustive `enum` state transitions, pure reducer `(State, Event) -> (State, Effects)` with no implicit wall clock, network, or RNG.
  - `serde` with `deny_unknown_fields` + `schemars` exporting JSON Schema contracts for the browser UI.
  - `proptest` stateful property tests for reordered/duplicated/expired events and boundary orderings.
  - Native `livekit` crate for M2 (Browser demonstration) egress muxing (measure jitter on 10–20 ms frames) and `ort` for local Silero VAD (`E25: consent & processing boundary`).
  - Separate execution-time authority and freshness re-check between reducer effects and external adapters.
- **Principal Console UI (M2: browser demonstration and later):** **TypeScript** browser client consuming generated JSON Schemas.
- **FX-1 · Blood language evaluation & optional core rewrite** (O3: Blood language watchlist). Track **Blood** (`anomalyco/blood`, Dec 2026). Its typed algebraic effects and generational references map cleanly onto a pure reducer, but Blood is explicitly **early pre-alpha** with documented memory-safety checker gaps, unaudited cryptography/TLS, no pre-1.0 stability, and no established LiveKit integration. Revisit an optional rewrite/port of the pure `daimond` kernel only after those blockers clear. This watchlist never blocks M1 (Offline contracts) through M4 (Deployment parity).

## Alternatives

- **Single LiveKit room with strict `TrackPermission` ACLs (`auto_subscribe=False`):** Lower hop count on takeover, but weakens structural isolation guarantees for `E04 (Mic isolation)` and still requires explicit permission verification. Deferred unless two-room latency disappoints in M2 (Browser demonstration).
- **Python 3.12 pure reducer + Pydantic v2 / `msgspec`:** Faster initial prototyping for high-level `google-genai`/`livekit-agents` SDKs, but weaker compile-time type separation and higher likelihood of moving the M2 (Browser demonstration) real-time 20 ms egress loop out of Python later anyway. Small standalone Python scripts remain permissible for ad-hoc M3 (Voice & telephony) eval notebooks if helpful.
- **Build main repo in Blood now:** Rejected due to pre-alpha status, checker gaps, and unaudited TLS/crypto — unacceptable for a privacy-sensitive voice boundary.

## Consequences

- M1 (Offline contracts) should run locally with zero external infrastructure (LiveKit, databases, Redis, SIP, or paid keys deferred).
- M3 (Voice & telephony) voice adapters (`gemini-live-1`, `gemini-live-duplex-1`, `gpt-live-1.2`) use WebSocket/WebRTC protocols directly from Rust, trading away off-the-shelf Python wrapper convenience in exchange for direct access to supported controls. Verify each API separately (V3: Gemini Live API parity).
- Egress framing overhead (estimated 20–60 ms, currently unobserved) must be measured in M2 (Browser demonstration) browser tests with receiver-side capture.

## Verification

Simulate E05 (Takeover race), E07 (Reconnect & restart), E11 (Recovery after stop), E22 (Split-brain publication) and E23 (Ambiguous external execution) with `proptest` in M1 (Offline contracts). In M2 (Browser demonstration), use independent receiver capture for E04 (Mic isolation), E05 (Takeover race), E07 (Reconnect & restart), E09 (Hold & transfer), E10 (Side channels), E11 (Recovery after stop), E15 (Reverse acoustic injection), E16 (Private playback bleed), E18 (Identity & disclosure transitions) and E22 (Split-brain publication). Measure browser capture, DSP, encoder, server and jitter queues separately. Repeat worker-drain tests on AWS and GCP in M4 (Deployment parity).

## Reversal Criteria

- Benchmark single-room ACLs if two rooms miss M2 (Browser demonstration) switchover or operational targets. Require the same isolation evidence.
- Consider a thin transport sidecar if M3-1 · Model comparison exposes missing Rust provider support.
- Revisit Blood only after pre-alpha, verified memory-safety checks and audited TLS/crypto.
