# The call from the user's seat

Cyrano should let someone delegate a phone call and stay involved as much or as little as they want. The person being called should know they're speaking with an AI representative. Use synthetic conversations throughout development.

## A complete call

1. **Brief.** Give a goal, permitted facts, spending or disclosure limits and a fallback by voice or text. Review who will be contacted and which facts may be shared. Start with no authority to commit.
2. **Connect.** Navigate a menu, wait on hold, recognise a human and handle transfers. Identify the agent and follow the applicable consent flow. Provide a safe exit if the recipient declines.
3. **Listen and steer.** Hear the external party and public voice. Privately ask for advice, supply corrections or change the goal while the call continues. Support typed input, spoken input, private audio replies and text-only replies. Make channel and microphone state obvious without relying on colour alone.
4. **Decide.** Distinguish asking about an offer from accepting it. Show the exact proposed action, amount, recipient and expiry. The user can decline, edit or grant narrow permission. A lost connection conveys no permission.
5. **Intervene.** Stop speech immediately where possible, take over explicitly and hand back. Never replay earlier private audio into the call. Indicate what the other party may already have heard.
6. **Step away.** Continue within delegated scope, pause or end safely when blocked. On return, show the last confirmed state, open offers, outstanding approvals and uncertain outcomes.
7. **Close.** Give the outcome, reference if supplied, promises made and follow-up. Separate reported statements from confirmed effects. Let the user control retention.

## First demonstration

Two independently authorised browser participants, one synthetic support call and a deterministic agent. The user can speak privately while support talks, see an approved request, stop playback and take over. Support can try to elicit a secret. The demo must expose routing evidence to the user without exposing private data to support. A typed-only mock is a useful milestone but cannot demonstrate microphone isolation.

Local development, AWS and GCP should run the same scenarios. Provider selection, cloud resources and the choice of programming language remain open. A telephone network, production identity checks, payments and real account changes are outside the first demo.
