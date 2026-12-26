# M0-3 · Convergence

Status: Accepted (provisional — maintainer may revise after detailed read)

The [workshop](README.md) asks whether another model earns its place, what can cross the privacy boundary and who gets to speak. Start with Option 3 for scripted replay. Test Option 5 on the same calls before attributing any benefit to a separate reasoning model.

## Evidence and attribution

- [GPT working paper](drafts/gpt.md) at `b70b86a` and [Gemini working paper](drafts/gemini.md) at `4399775` remain independent proposals.
- The 2026-12-26 handoff attributes further objections to Claude Opus 5.5 and GPT-6.3 Astra. Their reviews are summarised below. Separate review transcripts are unavailable here.
- **Documented** capabilities in [ADR-0002 (Voice runtimes)](../docs/adr/0002-voice-runtimes.md) reflect the December review of [Google](https://ai.google.dev/) and [OpenAI](https://developers.openai.com/) documentation. Exact page snapshots are pending. Runtime results remain unobserved.
- The [decision register](../trackers/decisions.md) indexes the maintainer’s direction. [M0-4 · Architecture & decision records](../trackers/tasks.md) remains open.

## Five options

| Option | Strongest case | Proposed disposition |
| --- | --- | --- |
| 1 · Shared multimodal session | Minimal latency and setup | Synthetic baseline only. The speaking model sees the fallback. |
| 2 · Two sessions with shared state | Easy catch-up | Reconsider only with bounded projection. A shared summary can disclose the same fallback. |
| 3 · Public voice, private adviser and deterministic broker | Independent contexts with few dependencies | M1 (Offline contracts) to M2 (Browser demonstration) baseline. Test whether deep reasoning delays interruptions. |
| 4 · Specialist voices and async strategist | Keeps slow analysis off the audio path | Specialisation alone leaves authority unresolved. Adding a hard broker leads to Option 5. |
| 5 · Asymmetric voices, broker and Frontier Private Orchestrator | Dedicated event-driven reasoning behind `daimond` | M3 (Voice & telephony) target. Measure additional latency, stale proposals, exposure and cost against Option 3. |

## [ADR-0001 · Information isolation](../docs/adr/0001-information-isolation.md)

**Common ground.** Separate contexts and make `daimond` responsible for authority (D0: deterministic policy kernel). Speech and DTMF can commit the user. Cancellation cannot undo delivery.

| Contribution | Dispute or counterexample |
| --- | --- |
| GPT builds directives from approved intents and fact IDs. | The catalogue can grow mid-call. An unexpected detail need not open a free-text channel. |
| Gemini adds inbound triggers, DTMF checks, timing tests and an emergency cutoff. | A 400–800 ms lookahead may release “Sure” before the transcript reveals a commitment. |
| Opus proposes reviewed text cards, a persistent offer latch and checking text before synthesis. | Numeric filters miss “my client would settle”. A reusable sentence can itself authorise an action. Independent text-only output from `gemini-live-1` remains unestablished. |
| Astra separates origin, disclosure and execution. | A new menu can make the same digit close an account. Two identical traces can both reveal a fallback. “Say yes to cancel” can change the meaning of queued audio. |

**Resolution.** Use three permissions (D2 = B: three boundary permissions), measure timing separately (D3 = A: content isolation, measured timing) and stall in character on uncertainty (D5 = B: stay in the Shadow). The maintainer prioritises natural routine speech only for short, low-stakes M3 (Voice & telephony) pilots (D1 = B: natural routine speech). The latch can miss “Leave everything as discussed?” and cutoff cannot recall “Absolutely”. Unacceptable misses or high-stakes scope trigger D1 = A (Controlled phrases everywhere).

**Smallest tests.** M1-1 · Replay runner checks both variants against an independent oracle, including identical-but-wrong output. M1-2 · Authority and cancellation challenges provenance, menu changes, uncertain receipts and playback races (E14: provenance taint & summary laundering; E19: amount mishear & menu-bound approval; E23: ambiguous external execution; E24: context changes during speech). M3-1 · Model comparison uses ten invented surprise questions to compare structured facts with one-shot TTS and measures missed commitments (E08: speech as action; E12: incremental commitment prefix; E24: context changes during speech).

## [ADR-0002 · Voice runtimes](../docs/adr/0002-voice-runtimes.md)

**Common ground.** Public turn control and private coaching need distinct interfaces. GPT explicitly separates asymmetric roles from adding a third model. Gemini argues for moving slow reasoning off the audio path and tuning telephony and WebRTC independently.

**Dispute.** Opus questions Gemini Duplex suitability and proposes testing GPT Live. Astra points out that 30 minutes entirely on standby costs $0.60 against an illustrative $0.258 for 30 minutes in and six out on Gemini Live 1. These are different billing models. Neither estimate establishes coaching quality or actual cost.

**Resolution.** The maintainer wants a Frontier Private Orchestrator (D6: Frontier Private Orchestrator) accessible directly by text or through optional `V_priv`. Start with text/PTT (D4 = C: per-call coaching mode). Prioritise `gemini-live-duplex-1` for hands-free coaching given credits and non-blocking tool scheduling. Keep `gpt-live-1.2` as an interchangeable challenger without existing credits. Both lack manual VAD and limit $0.02/min standby to WebRTC. Prioritise `gemini-live-1` for `V_pub`. Retain scripted and cascaded adapters for control and recovery.

**Smallest test.** M3-1 · Model comparison follows Astra’s three arms on identical synthetic calls. Compare shallow Option 3, interruptible background reasoning in the same adviser and Option 5 with a dedicated Orchestrator. Hold public voice constant. Compare negotiation outcomes, missed updates, overlap, stale advice (E14: provenance taint & summary laundering; E21: stale Orchestrator proposals), recovery and gross costs before credits. Vary voice families separately. A faster voice alone cannot establish an Option 5 advantage.

## [ADR-0003 · Media isolation](../docs/adr/0003-media-isolation.md)

**Common ground.** Stop and takeover bypass models. GPT proposes separate rooms and hostile subscription tests. Gemini highlights the latency advantage of silently pre-joining the public room and requires mute on missing `FLUSH_ACK`.

**Dispute.** Opus proposes one stable `cyrano-out` track, generation tags and a Python reducer. Astra shows how an old mic frame can acquire a new generation at dequeue and a worker can keep streaming after losing its database lease. A headphone indicator cannot certify acoustic isolation either.

**Resolution.** The maintainer favours Rust for both the pure reducer and the two-room mux, with a TypeScript console (D7: Rust core & TypeScript console). Require fresh capture after authorisation, local drain and independent epoch fencing at publication. Keep FX-1 · Blood language evaluation & optional core rewrite off the M1 (Offline contracts) to M4 (Deployment parity) critical path (O3: Blood language watchlist).

**Smallest test.** M2-1 · Browser call probes subscriptions, delayed frames and headphone removal (E04: mic isolation; E05: takeover race; E15: reverse acoustic injection; E16: private playback bleed). M2-2 · Recovery and measurement keeps an obsolete socket open (E22: split-brain publication) and measures receiver-side p95 switchover. Compare single-room ACLs only if latency or operational cost warrants it.
