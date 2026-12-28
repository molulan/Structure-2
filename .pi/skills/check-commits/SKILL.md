---
name: check-commits
description: Check that a branch's commit history is atomic, accurate and ready for main. Used by feature-reviewer, and by feature-manager before a pull request.
---

# Check the commits

Every commit stays in `main`'s history. Look at the branch's commits since `origin/main`, listed in the worktree and not in a clone:

- Each is one logical change, in an order that makes sense to read. A feature is divided by what the user can do, with the rules and the UI of a part together, not by layer.
- Each builds without warnings, also from clippy and about unused code, and passes its tests. Warnings about dependencies don't count. Check them one by one in a separate clone.
- Commits only add to each other. A commit may extend a line that an earlier one on the branch added if that adds functionality. It may not remove functionality from it, or only refactor, rename, move or fix it. Run `scripts/check-additive` and read everything it shows: EXTENDED lines must add functionality, and REPLACED ones are only fine if nothing is lost. It doesn't see lines moved to another file as they are, so look for those yourself. Changes that break this belong in the commit that added the line, but one big commit for everything is no solution.
- The message says what changed and, if it isn't obvious, why. It is accurate, and says what was tested and on which target.
- Nothing unrelated, generated or private is included.
