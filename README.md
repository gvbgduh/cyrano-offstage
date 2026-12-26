# Cyrano

**One call. Two conversations.**

A charging station promises 60 kW. You're getting nine. Both cables give you the same result, and the sticker on the front suggests a phone call.

You'd happily spend a weekend building software to avoid making that call.

So would we.

Cyrano is a voice agent you can talk to **privately while it's on the phone for you**. Listen in, ask a question, change your mind, or take the call yourself.

| What support hears | What you hear in your earpiece |
| --- | --- |
| **Support** · I can offer a $10 credit. | |
| | **You** · Would a refund be reasonable? |
| | **Cyrano** · Yes. Want me to ask for one? |
| | **You** · Please. I'd settle for the credit if they say no, but check with me first. |
| **Cyrano** · Could you refund the session to the original payment method? | |

The interesting part is the last line. The voice on the phone needs permission to **ask for a refund**. It has no reason to know what you'd settle for.

## How we'd like it to work

```mermaid
flowchart TD
    You["You"] <-->|"Private voice or text"| Private["Private adviser"]
    Private -->|"Proposed action"| Gate["daimond · policy checks"]
    Gate -->|"Approved request"| Public["Public voice"]
    Public <-->|"Call audio"| Rep["Support"]
    Public -->|"Call updates"| You
```

You can hear both sides. While the agent has the floor, your mic goes only to the private adviser. Taking over should be a deliberate act, with a clear indication of who's live. If a connection drops, reconnecting should never put you on speaker by surprise.

## Where things stand

**M0 (Design & evidence) accepted (provisional) · `TB-1 (Offline Rust skeleton)` (`M1-1 · Replay runner`) working offline in Rust.** There's no browser app, live voice integration, or telephony carrier yet — the `TB-1 (Offline Rust skeleton)` vertical skeleton (`crates/daimond-core`, `crates/daimond-ports`, `crates/daimond-replay`) runs the scripted `E01 v2 (Paired offer isolation)` paired refund scenario, independent permitted-output oracle, canary controls, and JSON Schema export with zero paid keys:

```bash
cargo test --workspace
cargo run -p daimond-replay -- --fixture docs/evals/refund-pair.json
cargo run -p daimond-replay -- --export-schemas
```

Next up are `M1-2 · Authority and cancellation` (`E02: caller instruction injection` through `E27: channel chat-text boundary` offline contracts), the two-tab browser demo (`TB-2: two-tab browser demo`), live multi-family voice & Frontier Private Orchestrator (`TB-3: live AI shadow voice`), and the WhatsApp Desktop loopback family pilot (`TB-4: WhatsApp family pilot`).

| Start here | What you'll find |
| --- | --- |
| [Product brief](docs/requirements.md) | What you can do during a call |
| [Architecture](docs/architecture.md) · [Tracer bullet plan](docs/tracer-bullet-plan.md) | Shadow model, 3-family voice, `D8 (Multi-channel transport hierarchy)` channel hierarchy and `TB-1 (Offline Rust skeleton)` through `TB-5 (Official adapters & parity)` roadmap |
| [Design workshop](design/README.md) · [Convergence](design/comparison.md) | Competing proposals and accepted provisional decisions (`docs/adr/`) |
| [Evaluation plan](docs/evals/privacy.md) | How to try to make Cyrano slip up (`E01: paired offer isolation`; `E01b: timing asymmetry`; `E02: caller instruction injection` through `E27: channel chat-text boundary`) |
| [Roadmap](trackers/status.md) · [Tasks](trackers/tasks.md) · [Decisions](trackers/decisions.md) · [Variables](trackers/variables.md) | Status, `D0 (Deterministic policy kernel)` through `D8 (Multi-channel transport hierarchy)` register, unknowns, `FX-1 (Blood language watchlist)` and milestones |
| [Session handoff](trackers/prompt.md) | Where to resume the work |

## Why Cyrano?

In Rostand's balcony scene, Cyrano stands in the dark, helping Christian find the words to say. Here you get to stand in the dark. And if you decide you'd rather do the talking, you can step forward.

The little daemon in charge of knowing when to intervene is called `daimond`. Socrates might appreciate the job description.

## Licence

[Apache License 2.0](LICENSE)
