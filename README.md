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

**Design stage.** There's no runnable app yet. The first demo will put you on both sides of a simulated call in two browser tabs. No phone number, SIP trunk or paid model key should be necessary to try the scripted scenario.

In the support tab, make an offer. In the private tab, change your instructions halfway through the reply. Then check exactly what crossed the boundary. We'll test the same sequence with different private instructions, dropped connections and late approvals.

| Start here | What you'll find |
| --- | --- |
| [Product brief](docs/requirements.md) | What you can do during a call |
| [Design workshop](design/README.md) | Competing proposals and open decisions |
| [Evaluation plan](docs/evals/privacy.md) | How to try to make Cyrano slip up |
| [Roadmap](trackers/status.md) · [Tasks](trackers/tasks.md) | What comes next, from the browser to AWS and GCP |
| [Session handoff](trackers/prompt.md) | Where to resume the work |

## Why Cyrano?

In Rostand's balcony scene, Cyrano stands in the dark, helping Christian find the words to say. Here you get to stand in the dark. And if you decide you'd rather do the talking, you can step forward.

The little daemon in charge of knowing when to intervene is called `daimond`. Socrates might appreciate the job description.

## Licence

[Apache License 2.0](LICENSE)
