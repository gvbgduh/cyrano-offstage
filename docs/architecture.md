# Cyrano Architecture Overview

Status: Accepted (provisional — maintainer may revise after detailed read)

## Stay in the Shadow

Support offers a $10 credit. You ask Cyrano privately whether to push for a refund. You might settle for the credit. Support already knows the amount. **Your willingness to settle stays private.**

You talk to the **Frontier Private Orchestrator** by text or through an optional private voice (`V_priv`). It suggests a move. You authorise a refund inquiry. **`daimond`**, the zero-LLM Rust firewall and authoritative media switchboard, builds a public directive from approved items alone. The public voice (`V_pub`) can ask for a refund. It has no authority to accept the credit.

This is a [provisionally accepted design](../design/comparison.md) for the [product brief](requirements.md), advancing through the [tracer bullet plan](tracer-bullet-plan.md). No runner, media bridge or provider benchmark exists yet. The [decision register](../trackers/decisions.md) indexes D0 (Deterministic policy kernel) through D8 (Multi-channel transport hierarchy).

## Who can speak?

```mermaid
flowchart LR
    subgraph External["External Plane (Untrusted)"]
        Sup["Support / Caller"]
        BusP["Bus P (Public Room)"]
        Vpub["V_pub (Onstage Voice)"]
        Sup <-->|"Call audio"| BusP
    end

    subgraph Kernel["Deterministic Boundary (Rust)"]
        Hold["Local pickup and processing gate"]
        Daimond["daimond (Pure Policy Kernel, Zero LLM)"]
        Mux["cyrano-out (Authoritative Egress Mux)"]
        PubLog[("public_ledger")]
        PrivLog[("private_ledger (encrypted)")]
        Hold -->|"Pickup signals"| Daimond
        Daimond -->|"Manual VAD and PublicDirective"| Vpub
        Vpub -->|"Candidate speech"| Mux
        Daimond -->|"Epoch and speaker lease"| Mux
        Daimond --> PubLog
        Daimond --> PrivLog
    end

    subgraph Shadow["Private Plane (You in the Shadow)"]
        Orch["Frontier Private Orchestrator"]
        Vpriv["V_priv (Optional Full-Duplex Front-End)"]
        BusU["Bus U (Private Room)"]
        User["You (Console and Earpiece)"]
        User <-->|"Direct text chat"| Orch
        User <-->|"Hands-free or PTT voice"| BusU
        BusU <-->|"Low-latency private audio"| Vpriv
        Vpriv <-->|"Async tools or client delegation"| Orch
    end

    BusP -->|"Caller audio"| Hold
    Daimond -->|"Consent and processing policy"| Hold
    Hold -->|"Policy-permitted audio"| Vpub
    Hold -->|"Inbound offer detector"| Daimond
    Mux -->|"Only outbound track"| BusP
    BusP -.->|"Strictly ONE-WAY monitor audio (ducked)"| BusU
    Daimond -->|"Labelled untrusted call updates"| Orch
    Orch -->|"Candidate intent, fact, or one-shot sentence"| Daimond
    User -->|"Explicit UI tap (Approve, Stop, Takeover)"| Daimond
    User -.->|"Fresh capture ONLY on explicit takeover"| Mux
```

## Component responsibilities

| Component | Boundary |
| --- | --- |
| TypeScript console | Shows microphone state, approval cards, pending effects and a principal-only diff of what would cross. Only authenticated user controls grant authority. |
| `Bus U` | Private LiveKit room for your mic, coaching and a one-way monitor of Support and outbound speech. Duck the monitor during coaching. |
| `Bus P` | Public LiveKit room for the simulated Support tab, loopback audio bridge (`TB-4: WhatsApp family pilot`) or later an authorised channel adapter (`ExternalChannelPort`, D8: multi-channel transport hierarchy). Support has no access to `Bus U`. |
| Frontier Private Orchestrator (`PrivateOrchestratorPort`, D6: Frontier Private Orchestrator) | Gemini/Neon, Claude or GPT reasons on briefs, questions, offers and surprises. Treat caller reports and all proposals as untrusted. Preserve origin through summaries. Check `policy_revision` and whether the request is still current (E14: provenance taint & summary laundering; E21: stale Orchestrator proposals). |
| `V_priv` (`PrivateVoicePort`) | Optional push-to-talk (PTT) or hands-free front-end. Text goes directly to the Orchestrator. Neither can approve or publish. |
| `V_pub` (`PublicVoicePort`) | Receives permitted caller audio, public history and approved directives. Sends candidate speech only to the mux. |
| `daimond` (D0: deterministic policy kernel) | Pure reducer `(State, Event) -> (State, Effects)`. Tracks connection, public speaker, delegation and user presence independently. Gates speech, tools and keypad digits (DTMF). Recheck authority at execution. |
| `cyrano-out` (D7: Rust core & TypeScript console) | Sole outbound publisher. Enforces speaker leases and checks `(call_id, worker_epoch, speaker_generation, capture_id, seq, authority_revision)` internally. |
| Local pickup and processing gate | Test hold suppression locally. Block cloud audio until disclosure and consent policy permits processing. Pickup alone grants nothing (E25: consent & processing boundary; V7: pickup & consent law). |
| Partitioned ledgers | Rebuild public sessions only from eligible `public_ledger` entries. Keep private state separate. Start in memory. Persistent storage and opt-in encrypted `private_ledger` retention remain subject to V9 (Retention & deletion policy). |

## What can cross?

[ADR-0001 (Information isolation)](adr/0001-information-isolation.md) proposes **authorised content isolation with measured timing exposure** (D3 = A: content isolation, measured timing). Private-only events never advance a public-visible `policy_revision`. Pauses and directive sequences can still reveal information. Test them separately from content (E01b: timing asymmetry; E10: side channels; E20: directive-sequence leakage).

**D2 = B (Three boundary permissions)** separates three permissions. M1 (Offline contracts) starts with the first and third.

1. **Disclose a fact.** Keep origin separate from `disclosure_approved` in the `FactCatalogue`. Approved facts remain available during offers.
2. **Say one exact sentence.** Bind approval to call, recipient, policy revision and expiry. Controlled TTS reads it once. Exclude it from reusable public context.
3. **Act once.** Bind consequential actions and DTMF to `(call_id, recipient, offer_revision, terms, approval_card_id, execution_route, menu_generation, digit, expiry, action_id)`. A changed menu invalidates the grant.

**D5 = B (Stay in the Shadow)** keeps you offstage. On an offer, surprise or ambiguity, stall in character while you confer. Pre-authorised low-risk steps may continue unattended. Takeover requires a deliberate choice, including in a critical fallback. Broken state, uncertain execution (E23: ambiguous external execution) or refused or uncertain consent (E25: consent & processing boundary) takes precedence over stalling. Fail closed.

## Channel hierarchy (`ExternalChannelPort`, `D8: multi-channel transport hierarchy`)

Cyrano is **not** limited to PSTN phone calls. External communication platforms sit behind one shared `ExternalChannelPort` trait with explicit `ChannelCapabilities` (`audio_duplex`, `supports_dtmf`, `supports_text_chat`, `supports_video`, `supports_multi_party`, `requires_disclosure_on_join`) so `daimond-core` stays channel-agnostic:

| Category | Platforms / Examples | Typical capabilities & constraints |
| --- | --- | --- |
| **Phone / Mobile (`TelephonyChannel`)** | PSTN/SIP trunks (LiveKit SIP + Crazytel, Twilio, mobile VoIP) | 8 kHz audio, RFC 4733 DTMF, IVR menus, holds and transfers (`V6: Australian SIP trunk`) |
| **Mobile Chat Apps (`MessagingVoiceChannel`)** | WhatsApp (official Business Calling API or OS virtual audio loopback for desktop pilot `TB-4: WhatsApp family pilot`), Telegram (`tgcalls`/MTProto or loopback), WeChat? (closed API; feasibility tracked under `V10: chat & meeting APIs & ToS`) | Wideband Opus, no DTMF, optional companion chat text gated by `E27 (Channel chat-text boundary)` |
| **Meeting Apps (`MeetingChannel`)** | Google Meet, Zoom, Teams (official SDK/bot or OS virtual audio device) | Multi-party speaker attribution (`V11: multi-party attribution & disclosure`; `E18: identity & disclosure transitions`), waiting rooms, chat sidebar gated by `E27 (Channel chat-text boundary)` |
| **Synthetic (`SyntheticChannel`)** | Offline M1 (Offline contracts) replay fixture harness, M2 (Browser demonstration) browser Support tab | Deterministic testing implementing the exact same `ExternalChannelPort` contract |

Companion outbound text messages in messaging or meeting apps pass the same positive-only projection and approval checks as spoken words (`E27: channel chat-text boundary`). See the [tracer bullet plan](tracer-bullet-plan.md) for how `TB-4 (WhatsApp family pilot)` pilots WhatsApp via desktop loopback before adding SIP/meeting SDK adapters in `TB-5 (Official adapters & parity)`.

## Voice selection and pilot limits

[ADR-0002 (Voice runtimes)](adr/0002-voice-runtimes.md) separates per-call coaching mode (D4 = C: per-call coaching mode) from provider choice. Start with text and PTT in the scripted M1 (Offline contracts) to M2 (Browser demonstration) design. Benchmark hands-free coaching in M3 (Voice & telephony). Provider capabilities below come from the December 2026 documentation review. Cyrano performance remains unobserved.

| Family | Proposed use |
| --- | --- |
| A · True full-duplex | **`gemini-live-duplex-1` first for hands-free `V_priv`**. Existing credits and non-blocking Orchestrator calls with `SILENT`, `WHEN_IDLE` or `INTERRUPT` scheduling could reduce dead air. Public use is experimental given missing manual VAD and manual interruption. **`gpt-live-1.2`** is an interchangeable challenger and fallback without existing credits. Both lack manual VAD and limit $0.02/min standby to WebRTC, excluding SIP and WebSockets. |
| B · Turn-controlled live audio | **`gemini-live-1` (GA) first for `V_pub`** and baseline private fallback. Verify manual VAD, interruption, 8 kHz telephony, silent text (`turn_complete=False`) and one-hour detached retention per API. |
| C · Cascaded and scripted | Deterministic M1 (Offline contracts) to M2 (Browser demonstration) adapters, controlled exact-sentence TTS and degraded failover (E17: provider session isolation). Compare a live STT + LLM + TTS cascade separately. |

**D1 = B (Natural routine speech) applies only to short, low-stakes M3 (Voice & telephony) pilots** such as food ordering, availability or information checks and charging-station support. Exclude government and high-stakes legal or financial calls (O1: government & high-stakes exclusion). At roughly 3–10 minutes, idle-cost optimisation can wait. Log gross costs before credits. Higher stakes could justify higher rates if scope changes.

Keep M1 (Offline contracts) to M2 (Browser demonstration) scripted. For eligible pilots, allow natural routine speech. Latch constrained speech on detected offers or confirmations, use manual voice activity detection (VAD) where supported and retain `cyrano-out` cutoff everywhere. A missed cue or changed question can turn a partial reply into a commitment. Cutoff cannot recall it. Revert to controlled phrases and verified slots everywhere (D1 = A: controlled phrases everywhere) for unacceptable misses or entry into high-stakes scope (E08: speech as action; E12: incremental commitment prefix; E24: context changes during speech).

## Four call paths

### Flow 1 · Shadow Steering on an Offer (The `$10` Credit Scenario)

```mermaid
sequenceDiagram
    participant Sup as Support
    participant Out as cyrano-out
    participant D as daimond
    participant Vpub as V_pub
    participant Orch as Private Orchestrator
    participant You as Console

    Sup->>D: "We can offer a $10 credit. Want me to apply it?"
    Note over D: Latch constrained mode and hold the turn
    D->>Vpub: Render approved stall
    Vpub->>Out: Candidate speech
    Out-->>Sup: "One moment, let me check with the account holder."
    D->>Orch: Labelled untrusted event [caller offered $10 credit]
    You->>Orch: "Would a refund be reasonable? I would settle for $10 if they refuse."
    Note over Orch,You: Fallback stays strictly on Private Plane
    Orch-->>You: "Yes — want me to ask for a refund to the original payment method?"
    Orch->>D: CandidateDirective(intent=request_refund, policy_revision=R)
    D-->>You: Show inquiry card and private diff
    You->>D: Tap Approve (single-use, inquire_only)
    Note over D: Build PublicDirective from scratch (no private prose copied)
    D->>Vpub: PublicDirective(intent=request_refund, authority=inquire_only, facts=[])
    Vpub->>Out: Candidate speech
    Out-->>Sup: "Could you refund the session to the original payment method?"
```

### Flow 2 · Mid-Call Surprise Fact & One-Shot Exact Utterance (`D2 = B: three boundary permissions`)

```mermaid
sequenceDiagram
    participant Sup as Support
    participant Out as cyrano-out
    participant D as daimond
    participant TTS as Controlled TTS
    participant Orch as Private Orchestrator
    participant You as Console

    Sup->>D: "Did you try unplugging for 30 seconds, and which bay are you in?"
    D->>TTS: Render approved stall
    TTS->>Out: Candidate stall
    Out-->>Sup: Give me a second to check.
    D->>Orch: Labelled untrusted question from Support
    You->>Orch: "Bay 2, rebooted twice — do not mention I am in a rush."
    Orch->>D: Propose StructuredFact(bay=2) + OneShotUtterance("I tried bay 2 and rebooted twice.")
    D-->>You: Review card distinguishing reusable fact vs one-shot verbatim sentence
    You->>D: Approve sentence only, leave fact unapproved
    Note over D: Bind sentence to call, recipient, policy_revision and expiry
    D->>TTS: Speak exact sentence once (never promoted into reusable V_pub context)
    TTS->>Out: Single-use audio
    Out-->>Sup: "I tried bay 2 and rebooted twice."
```

### Flow 3 · Emergency Stop & Voluntary Takeover / Handback (`E05: takeover race`, `E16: private playback bleed`)

```mermaid
sequenceDiagram
    participant Sup as Support
    participant Mux as cyrano-out Egress Mux
    participant D as daimond
    participant Vpub as V_pub
    participant You as Console

    Note over Sup,Vpub: V_pub is currently speaking
    You->>D: Tap STOP or TAKEOVER (explicit UI gesture)
    Note over D: Bypass all models. Increment speaker_generation
    D->>Vpub: CANCEL_OUTPUT + revoke speaker lease
    D->>Mux: Mute egress and flush revoked generation
    Note over D,You: For takeover, drain private playback and switch to text only
    alt Timeout, missing FLUSH_ACK or incomplete drain
        Note over Mux: FAIL CLOSED — remain muted. Never open mic over stale audio
    else Stop only
        Mux-->>D: FLUSH_ACK, remain muted
    else Explicit Takeover confirmed and private playback drained
        Mux-->>D: FLUSH_ACK for revoked generation
        D->>Mux: Grant takeover lease
        You->>Mux: Open FRESH mic capture (capture_id created AFTER authorisation)
        Mux-->>Sup: Your live voice on the same cyrano-out track
        Note over You,D: Handback mutes the user, waits for drain and grants a fresh V_pub lease
    end
```

### Flow 4 · Reconnect, Worker Crash & Ambiguous External Effects (`E07: reconnect & restart`, `E22: split-brain publication`, `E23: ambiguous external execution`)

```mermaid
flowchart TD
    Fail["Disconnect, Worker Restart, or Crash"] --> Split{"What failed?"}
    Split -->|"Principal browser or phone dropped"| KeepScope["V_pub continues ONLY pre-authorised low-risk steps (hold or menu)"]
    KeepScope --> HitGate{"Hits offer or approval gate?"}
    HitGate -->|"Yes"| Stall["Stall safely or end politely per policy (never widens authority)"]
    KeepScope --> Rejoin["On reconnect: mic starts HARD-MUTED + ledger catch-up summary"]

    HitGate -->|"No"| KeepScope
    Split -->|"daimond worker crashed"| Fence["New worker takes worker_epoch, cyrano-out rejects old epoch frames (E22: split-brain fencing)"]
    Fence --> Rebuild["Rebuild V_pub strictly from public_ledger (zero private context)"]
    Rebuild --> Amb{"Pending DTMF or external action?"}
    Amb -->|"No pending effect"| Ready["Resume within verified scope"]
    Amb -->|"Confirmed receipt"| Receipt["Reconcile once"] --> Ready
    Amb -->|"Uncertain receipt"| Reconcile["Mark UNCERTAIN, notify principal, reconcile — NEVER blind-retry (E23: ambiguous execution)"]
```

## Implementation and evidence

[ADR-0003 (Media isolation)](adr/0003-media-isolation.md) pairs Rust with a TypeScript console. `TB-1 (Offline Rust skeleton)` (`M1-1: replay runner`) now implements the pure reducer (`daimond-core`), trait boundaries (`daimond-ports`), and `E01 v2 (Paired offer isolation)` offline runner (`daimond-replay`) with `serde(deny_unknown_fields)`, `schemars` and `proptest`. Add the native `livekit` crate for the M2 (Browser demonstration) mux and `ort` for local Silero VAD. Observed WSL toolchain (`2026-12-26`): `rustc 1.101.0` and `cargo 1.101.0` (upgraded from `1.82.0` for edition 2024 transitive crate compatibility). LiveKit/ONNX dependency compatibility remains untested.

**FX-1 · Blood language evaluation & optional core rewrite** (O3: Blood language watchlist) stays off the M1 (Offline contracts) to M4 (Deployment parity) critical path. [Blood](https://github.com/anomalyco/blood) is pre-alpha with memory-safety checker gaps and unaudited TLS/crypto.

[Evaluation plan](evals/privacy.md) · [Refund fixture](evals/refund-pair.json) · [Open variables](../trackers/variables.md) · [Work queue](../trackers/tasks.md)
