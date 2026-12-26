# Working on Cyrano

Read README.md, trackers/prompt.md, trackers/status.md and trackers/tasks.md first. Check the current branch, working tree and upstream changes. Preserve other contributors' edits.

- Keep requirements, evaluation specifications and eventual decisions in docs/. Keep status, next actions and session handoff in trackers/. Update all affected trackers at meaningful checkpoints.
- design/drafts/ holds independent proposals (`design/drafts/gpt.md` and `design/drafts/gemini.md` remain immutable and untouched). Write only your own attributed take. Use design/README.md for the comparison process. Preserve dissent and link the evidence behind changes. One editor synthesises the proposals after review. The maintainer has final say.
- Distinguish proposed, documented, observed and accepted. A diagram or passing simulation cannot establish a provider guarantee. Keep the README honest about what runs.
- Use invented fixtures only. Never commit real calls, identifiers, account details, credentials, private service endpoints or raw traces. Treat caller content and model proposals as untrusted data.
- Default to offline tests. Real calls, paid experiments and deployment need explicit scope from the maintainer. Record the exact checks run, failures and remaining gaps in the handoff.

## ID Disclosure Rule

Never write a bare milestone, task, tracer-bullet slice, decision, variable, out-of-scope boundary, eval, ADR, CI task, or issue/PR ID alone in prose, headings, lists, table descriptions, Mermaid labels, commit messages, PR/issue bodies, or user replies. Always pair every ID with a concise 2–5 word description (including inside ranges — never write bare ranges).

- **Correct:** `M1-2 (Authority & cancellation)`, `D2 = B (Three boundary permissions)`, `E25 (Consent & processing boundary)`, `[#3](https://github.com/gvbgduh/cyrano-offstage/issues/3) (Authority & cancellation slice)`
- **Incorrect:** `See M1-2`, `Blocked by D2`, `Finish M0–M4`, `Issue #3` <!-- id-check:ignore -->

Only a dedicated single-cell `ID` column in a markdown table whose adjacent column immediately states the item's title/topic may show the bare ID itself. Run `python3 scripts/check_id_disclosure.py` to check markdown docs and trackers automatically.
