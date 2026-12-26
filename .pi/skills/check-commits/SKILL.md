---
name: check-commits
description: Check that a branch's commit history is atomic, accurate and ready for main. Used by feature-reviewer.
---

# Check the commits

Every commit stays in `main`'s history. Look at the branch's commits since `origin/main`, listed in the worktree and not in a clone:

- Each is one logical change, in an order that makes sense to read.
- Each builds and passes its tests. Check them one by one in a separate clone.
- No commit fixes an earlier one on the same branch. It should be folded in.
- The message says what changed and, if it isn't obvious, why. It is accurate, and says what was tested and on which target.
- Nothing unrelated, generated or private is included.
