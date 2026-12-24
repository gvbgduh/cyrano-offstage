# Next session · Independent review, then synthesis

Use the section matching your role. Start from the latest main revision and read [AGENTS.md](../AGENTS.md), the [README](../README.md), [brief](../docs/requirements.md), [workshop](../design/README.md), [status](status.md), [tasks](tasks.md) and [evaluation plan](../docs/evals/privacy.md). This is a design handoff. No live calls, paid services or infrastructure are needed.

## Gemini · M0-2 independent challenge

Write your own proposal in `design/drafts/gemini.md`. Form your preferred design from the brief first. Then read the [GPT working paper](../design/drafts/gpt.md) and add a critique. Keep your own reasoning and disagreements visible. Leave the GPT paper and canonical ADRs untouched.

Compare the five options, especially 3 and 5. Walk through the same $10 offer with two different private fallback positions. Show what each model, browser, tool and log can observe. Identify one way your own proposal could still leak or commit without authority. Specify a failing test, expected evidence and a result that would change your recommendation.

Cover simultaneous audio, private replies, takeover buffers, late tool results, disconnection, IVR and long holds. Separate provider documentation from experiments and guesses. Explain how you would test locally, on AWS and on GCP. Propose improvements to deterministic evals. Cite primary sources for changing provider claims.

If you have write access, commit your draft and update the affected trackers. Otherwise return the complete Markdown and base revision for the maintainer to import. Do not claim a commit you cannot verify.

## Maintainer's orchestrator · M0-3 convergence

Check that both attributed drafts exist and record their commit IDs. If one is missing, identify the gap and preserve it. Never manufacture the missing author's position. Once both exist, compare them in `design/comparison.md` using the [workshop questions](../design/README.md). Distinguish agreement, conflicts, evidence, reversible experiments and decisions needing the maintainer. Preserve both originals.

Review the comparison with the maintainer before marking any decision accepted. Prepare one proposed ADR per mature topic. Start implementation with the smallest offline paired replay once authorised. Keep the browser demo independent of carrier accounts. Update status, tasks and this handoff with evidence and the exact next step.

## Initial handoff

The first contribution covers the product brief, draft architecture and offline acceptance criteria. The JSON fixture is data only. No evaluation runner exists yet. No model, carrier or cloud is selected.
