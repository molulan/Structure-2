---
name: check-docs
description: Check that AGENTS.md, the skills and the process files stay short, current and free of repetition. Use before a pull request that changes any of them, or when the user asks to check or clean up the docs.
---

# Check the docs

The docs are `AGENTS.md` and everything in `.pi/`. When you check all docs, `shared/decisions.md` is one too. Each `feature.md` is left to `check-spec`.

Have a fresh subagent do the check, and handle what it finds, as described in [the review process](../../review-process.md). Here you make the fixes yourself.

- **For a change:** compare each new or changed rule with all the docs, and check what it makes outdated.
- **For all docs:** go through them rule by rule.

## What to look for

- **Repeated:** the same rule in two places. Keep it where everyone who needs it reads it, and link to it only where needed.
- **Contradicting:** two rules that can't both be followed.
- **Outdated:** it names a file, script, tool, step or situation that no longer exists.
- **In the wrong place:** a rule for every agent in one skill, or a rule for one agent in `AGENTS.md`.
- **Not worth its space:** an agent would do the same without it, or it says in many words what fits in few.

Before you suggest removing a rule, look up with `git log -S` why it was added. It may prevent something that once went wrong: then say so, and only suggest removing it if that can't happen anymore.

Removing or changing what a rule means is never obvious. Removing an exact repetition or correcting a dead link is.
