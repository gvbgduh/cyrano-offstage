# Working on Cyrano

Read README.md, trackers/prompt.md, trackers/status.md and trackers/tasks.md first. Check the current branch, working tree and upstream changes. Preserve other contributors' edits.

- Keep requirements, evaluation specifications and eventual decisions in docs/. Keep status, next actions and session handoff in trackers/. Update all affected trackers at meaningful checkpoints. Pair task IDs with descriptive titles.
- design/drafts/ holds independent proposals. Write only your own attributed take. Use design/README.md for the comparison process. Preserve dissent and link the evidence behind changes. One editor synthesises the proposals after review. The maintainer has final say.
- Distinguish proposed, documented, observed and accepted. A diagram or passing simulation cannot establish a provider guarantee. Keep the README honest about what runs.
- Use invented fixtures only. Never commit real calls, identifiers, account details, credentials, private service endpoints or raw traces. Treat caller content and model proposals as untrusted data.
- Default to offline tests. Real calls, paid experiments and deployment need explicit scope from the maintainer. Record the exact checks run, failures and remaining gaps in the handoff.
