# CLAUDE.md

This is the Claude Code adapter. Follow shared rules in `AGENTS.md`; treat the code and
`docs/architecture.md` as technical truth. Do not duplicate them here.

## Reading Order

1. Read `AGENTS.md`.
2. Read the user's task and every referenced file or URL.
3. Read the relevant sections of `docs/architecture.md`.
4. If `.project.local/` exists, use relevant plans and ADRs as supplemental context only.
   Never commit or cite that directory.

## Claude Code Workflow

- Resolve discoverable questions by inspecting the repository before asking the user.
- Check `git status` before editing and preserve unrelated or user-authored changes.
- Keep one reviewable goal; surface decisions that materially alter scope.
- Prefer targeted searches and the smallest relevant validation before running the full
  gate defined in `AGENTS.md`.
- When behavior, commands, APIs, structure, or constraints change, reconcile
  `README.md` and `docs/architecture.md`.

## Handoff

Respond to the user in Japanese. Report the outcome first, then list changed files,
commands run with their results, and any known limitation or remaining work.
Never claim a check passed unless it was executed in the current session.
