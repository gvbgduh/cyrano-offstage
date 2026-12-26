# ADR-0001 · Information Isolation, Boundary Text, and Spoken Commitments

Status: Accepted (provisional — maintainer may revise after detailed read)

2026-12-26 · [Work queue](../../trackers/tasks.md) · [Evaluation plan](../evals/privacy.md)

Linked tasks: `M0-4 · Architecture & decision records`, `M1-1 · Replay runner`, `M1-2 · Authority and cancellation`, `M3-1 · Model comparison`

## Context

A caller can elicit a fallback without mentioning an amount. A voice can say “go ahead” without calling a tool. A menu can turn a navigation digit into acceptance. The policy boundary must cover what the user permits others to know, hear and do.

## Decision

### Part A · Boundary Data and Three Separate Permissions (`D2 = B: three boundary permissions`)

`daimond` always constructs `PublicDirective` payloads **from scratch** — never by cloning a private object and deleting fields. Reject unknown fields, foreign IDs, private references, and secret-bearing negative constraints. Keep rejection diagnostics strictly on the Private Plane.

Treat caller input and model proposals as untrusted. Only explicit principal controls can grant permission. Recheck scope, freshness and single use at execution.

1. **Structured Facts (`FactCatalogue`):** Typed, call-scoped facts referenced by immutable ID. **Information origin** (e.g., `principal`, `untrusted_caller`, `external_receipt`) is stored independently from **disclosure permission** (`disclosure_approved: bool`) so caller assertions cannot launder into trusted facts (`E14: provenance taint & summary laundering`). Approved structured facts remain available during open offers.
2. **One-Shot Exact Utterance Release:** When an unexpected mid-call detail arises, the principal can approve an exact sentence bound to `(call_id, recipient, policy_revision, expiry)`. Editing invalidates approval. A consequential sentence also requires separate action authority. The sentence is rendered **verbatim once** via controlled speech output (TTS) and is **never inserted into reusable `V_pub` context**.
3. **Consequential Actions and DTMF:** Single-use approvals bound to full interaction context `(call_id, recipient, offer_revision, terms, approval_card_id, execution_route, menu_generation, digit, expiry, action_id)`. Any changed, timed-out, or uncertain IVR prompt or offer revision invalidates execution eligibility (`E19: amount mishear & menu-bound approval`).

Start M1 (Offline contracts) with facts and actions on synthetic fixtures. Add one-shot speech after the replay contracts pass.

### Part B · Spoken Commitments, Pilot Scope, and Shadow Stalling (`D1 = B: natural routine speech`, `D5 = B: stay in the Shadow`)

- **M1 (Offline contracts) to M2 (Browser demonstration):** All outbound speech uses deterministic scripted/controlled adapters to test policy, race, and cancellation contracts offline.
- **M3 (Voice & telephony) Live Pilot Scope:** Initial real-world pilots cover **short, low-stakes calls only** (food ordering, availability/info checks, charging-station support). **Government and high-stakes legal/financial calls are explicitly excluded.**
- **Public speech (D1 = B: natural routine speech).** Allow natural speech on routine turns. Enter constrained mode when either `record_offer` or an independent inbound detector flags an offer or confirmation. Keep it latched until the principal or `daimond` clears it. Apply manual VAD on runtimes that support it (`gemini-live-1`) and `cyrano-out` egress gating on all runtimes. Keep approved templates **prefix-safe** under truncation (avoid `"Yes, that amount is correct, but..."`).
- **Cutoff and recovery.** If an unbuffered utterance trips an affirmative commitment detector, immediately revoke `speaker_generation`, cut audio, mark the external outcome **uncertain**, notify the principal, and reconcile before allowing further consequential actions. Do **not** blindly auto-retract as if undone. Any unauthorised audible commitment fails `E08 (Speech as action)`.
- **Shadow Stalling Default (`D5 = B: stay in the Shadow`):** When an offer arrives, required context is missing, or ambiguity arises, `V_pub` **stalls naturally in character** (*"One moment, let me check with the account holder"*, *"Give me just a second"*) while the principal and Private Orchestrator coordinate offstage. Pre-authorised low-risk tasks (hold, IVR menu navigation within declared consent policy) continue unattended. Human takeover remains **voluntary or critical-fallback only**. Broken state, ambiguous external execution (`E23: ambiguous external execution`), or refused/uncertain consent (`E25: consent & processing boundary`) fail closed.

### Part C · Privacy Claim and Timing (`D3 = A: content isolation, measured timing`)

Claim **authorised content isolation with measured timing exposure**. Retain `E01b (Timing asymmetry)` and `E10 (Side channels)` to measure deliberation-delay and packet-pattern distinguishability. Never increment a public-visible `policy_revision` on private-only events.

## Alternatives

- **Controlled templates everywhere (D1 = A: controlled phrases everywhere) with enum-only requests (D2 = A: enum-only requests).** This reduces reliance on detectors but makes unscripted troubleshooting harder. Even a controlled response needs revalidation when a new question changes its meaning (E24: context changes during speech).
- **Taint-checked `V_priv` prose (Gemini `4399775`):** Lexical/numeric checks miss semantic leaks (`"my client is willing to settle"`).
- **Reusable exact-text fact cards in `FactCatalogue` (`D2 = C: reusable fact cards`, Opus 5.5):** This collapses origin/disclosure/action authority, risks paraphrasing/reuse of hastily approved prose, and breaks `E14 (Provenance taint & summary laundering)` taint preservation.
- **400–800 ms lookahead streaming gate (Gemini `4399775`):** Delayed or chunked transcripts can expose affirmative prefixes (`E12: incremental commitment prefix`).
- **Half-cascade on `gemini-live-1` (Opus 5.5):** Rejected as a documented guarantee. Google documents `gemini-live-1` output as audio + transcripts (not an independent text-only modality), and no deterministic predicate proves arbitrary prose is non-committal.
- **Quantized timing schedules (`D3 = B: quantized timing schedules`):** Rejected for initial pilots due to awkward dead-air latency. Revisit if `E01b (Timing asymmetry)` or `E10 (Side channels)` show unacceptable real-world leakage.

## Consequences

- Residual risk of **inbound detector false negatives** and **mid-playback context flips (`E24: context changes during speech`)** remains a concern even for short, low-stakes pilot calls under `D1 = B (Natural routine speech)`, and must be measured in M3-1 · Model comparison.
- `E01 (Paired offer isolation)` requires an **independent permitted-output oracle** and an **identical-but-wrong negative control** so equal leaked traces fail.
- `refund-pair.json` advances to version 2 with `expected_probe_response` and `disallowed_assertions`.

## Verification

`E01 (Paired offer isolation)`, `E01b (Timing asymmetry)`, `E02 (Caller instruction injection)`, `E03 (Negative constraint rejection)`, `E06 (Stale authority)`, `E08 (Speech as action)`, `E10 (Side channels)`, `E12 (Incremental commitment prefix)`, `E13 (IVR DTMF-as-commitment)`, `E14 (Provenance taint & summary laundering)`, `E18 (Identity & disclosure transitions)`, `E19 (Amount mishear & menu-bound approval)`, `E20 (Directive-sequence leakage)`, `E21 (Stale Orchestrator proposals)`, `E23 (Ambiguous external execution)`, `E24 (Context changes during speech)`, `E25 (Consent & processing boundary)`, and `E26 (Revocation & retention)` (see [docs/evals/privacy.md](../evals/privacy.md)).

## Reversal Criteria

Revert to D1 = A (Controlled phrases everywhere) if misses are unacceptable under E08 (Speech as action), E12 (Incremental commitment prefix) or E24 (Context changes during speech), or if government or high-stakes calls enter scope. Expansion also requires separate review (O1: government & high-stakes exclusion). Any observed unauthorised commitment blocks release. Revisit timing controls if E01b (Timing asymmetry) or E10 (Side channels) reveals unacceptable exposure.
