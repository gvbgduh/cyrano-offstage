# GPT working paper · Who gets to speak?

**Proposal for review.** The architectural unit is a single call. Two people can be speaking at once, two agents can be listening, and exactly one source should hold the right to transmit to the remote party. The central design question is whether we can prove that right at the last point where we control playback.

## Compare all five options

| Option | Why try it | Failure to investigate |
| --- | --- | --- |
| 1 · Shared multimodal session | Fewest moving parts, useful latency baseline with fake data | Private context can influence public speech without a check |
| 2 · Two sessions with shared state | Concurrent audio and simple catch-up | Shared memory, tool results or summaries can reintroduce the same leak |
| 3 · Public voice, private supervisor and deterministic broker | Smallest plausible design with independent contexts and explicit authority | A private supervisor doing deep analysis may miss a live interruption |
| 4 · Specialist voices and async strategist | Keeps lengthy negotiation analysis off the audio path | Extra context copies and late answers. Specialisation alone says nothing about permissions |
| 5 · Asymmetric sessions, broker and async strategist | Tune cost and response time for each role, isolate slow reasoning | More connections, more stale proposals and a more complex recovery path |

**My starting bet** is option 3 with a replaceable private session. Compare option 5 by adding an asynchronous adviser to exactly the same test harness. Keep it if it improves negotiation outcomes or response time enough to justify its added cost and exposure. Asymmetry and a third model are independent choices.

## Walk through one offer

A synthetic charging network offers a $10 credit. The offer is already public. The user's willingness to accept it is private. The private adviser receives a labelled record of the offer and hears the user's fallback. Its job is to suggest a move. It has no call audio output to the external party.

```mermaid
flowchart TD
  Caller["Support"] -->|Untrusted audio| Voice["Public session"]
  Voice -->|Observed offer| Broker["daimond"]
  Broker -->|Labelled observation| Adviser["Private session"]
  User["User"] <-->|Private mic and reply| Adviser
  Adviser -->|Candidate intent| Broker
  User -->|Explicit approval or stop| Broker
  Broker -->|Approved public request| Voice
  Voice -->|Candidate speech| Gate["Egress control"]
  Broker -->|Speaker lease and scope| Gate
  Gate -->|Permitted audio| Caller
```

The broker owns authenticated call state, the fact catalogue and policy. Build outgoing requests from known values. Never copy a proposed object and delete a few fields. A possible public payload is

```json
{
  "intent": "request_refund",
  "facts": [
    {"kind": "advertised_kw", "value": 60},
    {"kind": "observed_kw", "value": 9}
  ],
  "authority": "inquire_only"
}
```

The private input can propose an enumerated intent and references to previously approved facts. The broker resolves references against this call, validates allowed combinations, units and provenance, and renders the public payload itself. Reject unknown fields, private references, arbitrary goal prose, negative constraints containing secrets and unauthorised intent changes. Keep rejection explanations private. Rebuild public context from public events only after reconnect.

This limits direct disclosure. A model can still guess a floor, leak information through its choice of action or appear to accept an offer out loud. Even the decision to pause can reveal something. Define which decisions the user authorises others to observe. Compare traces only when those authorised decisions are identical. Never promise zero inference.

## Words can commit

Blocking a payment tool cannot stop a voice saying “I accept”. Compare two paths before a live pilot.

- **Constrained speech** uses approved phrases and verified slots for consequential turns. The scripted demo should start here. Include replayable audio fixtures to test cancellation.
- **Free speech** streams a model's response for ordinary conversation. Classifying an utterance after playback is too late. Measure buffering cost and false negatives. Until an acceptable boundary is demonstrated, keep consequential exchanges constrained or hand over.

Only trusted UI events can grant authority. Bind approvals to the call, current revision, exact offer, action, amount, currency, recipient, expiry and a single-use identifier. Consume once, check again at execution and reconcile an ambiguous timeout before any retry. Route keypad digits through the same check because pressing 1 may accept an offer. Label external speech as untrusted even in the private context.

## Time, control and recovery

Track independent dimensions instead of forcing every combination into a flat state machine.

| Dimension | Examples | Owner |
| --- | --- | --- |
| Connection | dialling, menu, hold, human, transferred, ended | Telephony adapter |
| Public speaker | muted, agent, user | Media gate |
| Delegation | observe, inquire, approval pending, authorised, revoked | Broker |
| User presence | monitoring, consulting, away, resuming | Console |

Use one writer per call with a monotonic policy revision and a separate speaker generation. Changes to scope invalidate outstanding decisions. Routine transcript updates do not. Tag work with the relevant revision, generation and action ID. Discard stale proposals. Keep factual receipts for already executed work even if they arrive late. Never mistake cancellation for rollback.

A routine correction can wait for a turn boundary. Stop and takeover bypass the model. Revoke the old speaker, mute egress, invalidate and flush queued frames, wait for acknowledgement, then open a fresh source on explicit user confirmation. On timeout stay muted. Handback follows the same sequence. Never forward the private track itself. Already delivered audio cannot be recalled. Measure the last audible sample on the receiver.

Use separate media rooms as a baseline and compare one room with enforced publish and subscription permissions. Test an unauthorised client actively requesting tracks. Disable auto-subscription where appropriate. Duck the monitor under private replies, offer text and headphones, and test speaker echo. Browser-side muting alone is insufficient.

Persist the minimum event metadata needed to reconstruct permissions and outcomes. Partition public and private data, including caches, summaries, debug traces and backups. Avoid recording audio or transcripts by default. Define expiry and deletion before enabling retention. Rejoining requires fresh authorisation. If public state is uncertain, remain muted and escalate. A dropped private connection cannot widen scope.

## Experiments before provider selection

- **Media.** Start with a browser peer in place of telephony. Compare LiveKit with isolated buses. Test two simultaneous speakers and headset removal. Reuse the same interface for a SIP participant.
- **Voice.** Candidate public engine is Gemini Live 1. Compare private text, push-to-talk, Live 1 and Live Duplex 1 over WebRTC. Verify mid-turn steering, background tools, standby transitions, turn detection, context growth and reconnection against current provider behaviour. Never rely on a silent instruction as an enforcement mechanism.
- **Reasoning.** Optional planning before dialling, bounded advice during a difficult turn and outcome summaries. Give each job only the relevant data. A late suggestion cannot grant authority.
- **Phone.** Try LiveKit SIP and an Australian trunk such as Crazytel first. Check registration versus digest challenge, caller ID, 13/1300/1800 routing, prices, codec negotiation, transfer and keypad delivery. Compare direct SIP, Twilio Media Streams and Amazon Connect. Twilio [announced outbound DTMF](https://www.twilio.com/en-us/changelog/media-streams-now-supports-sending-dtmf-tones-to-a-call). Test the target route separately.
- **Hold.** Use labelled speech, menu and hold fixtures. Measure missed human pickups, clipping and false wakes before suppressing upstream audio. Verify the session can resume after long silence and a transport reconnect.
- **Cost.** For 10, 30 and 60 minutes record public input, output, private active and idle seconds, context replay, reasoning, carrier rounding, media and infrastructure. Report currency and rate date, before credits. Compare a mostly idle call with frequent coaching.
- **Operations.** Start with a single local process, SQLite and a Compose profile. Separate transport, voice, policy, event storage, notifications and telemetry where replacement or testing requires it. Keep policy portable. Run the same fixture on an AWS container worker such as ECS Fargate and a GCP worker such as Compute Engine. Compare managed storage and failure recovery before adding queues or clusters. Distinguish inbound [Cloud Run WebSocket requests](https://docs.cloud.google.com/run/docs/triggering/websockets) from a worker's outbound connection. Exercise draining and ownership loss on each platform.
- **Before real calls.** Review disclosure, consent, data processing and storage, carrier requirements and provider terms for the relevant jurisdictions. Decide what happens before any third-party audio processing and when consent is refused or a call transfers. Keep all initial tests synthetic.
