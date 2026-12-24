# Design workshop

Start with the [brief](../docs/requirements.md) and the [evaluation plan](../docs/evals/privacy.md). These express intended behaviour. No architecture decision has been accepted.

[GPT working paper](drafts/gpt.md) is one contribution. Gemini will write its own independently. Suggested location for that contribution is `design/drafts/gemini.md`. A later editor should read both at recorded revisions and write one comparison before drafting decisions.

| Candidate record | Question to settle | Evidence to bring |
| --- | --- | --- |
| 0001 · Information isolation | What may cross the boundary, and who can authorise words or effects? | Paired private inputs, approval race, malicious caller and outbound payload traces |
| 0002 · Voice sessions | Does the private adviser need a persistent full-duplex session? | Compare on-demand and always-on latency, overlap and billed idle time |
| 0003 · Media and simulation | Can we change speakers safely under loss and reconnect? | Two-tab captures, access checks and a stale-buffer test |

## Convergence procedure

For each question record each author's strongest case, common ground, disputed assumptions, a counterexample and the smallest experiment that could change the choice. Link task IDs with titles. Compare options 3 and 5 on the same workload and keep the other options available for reconsideration.

If evidence is missing, label it pending. Record objections alongside the proposed resolution and bring consequential trade-offs to the maintainer. Only then write a single proposed ADR per settled topic in docs/adr/ with context, alternatives, consequences, verification and reversal criteria. Mark acceptance only after the maintainer decides. Preserve the original drafts or link their immutable revisions.
