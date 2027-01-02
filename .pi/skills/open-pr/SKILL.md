---
name: open-pr
description: Check a branch, write a short description and open its pull request. Use for every pull request, in the feature flow and outside it.
---

# Open a pull request

## 1. Check

1. The worktree is clean. After `git fetch`, the branch is not behind `origin/main`; if it is, rebase it. Then the tests pass.
2. Run `scripts/check-issues` with every issue the branch works on. A decision it shows has to change first.
3. If the branch changes `AGENTS.md` or `.pi/`, run `check-docs`.
4. Have a fresh subagent run `check-commits` on the final commits, also if a review did: a rebase or a late change can break the history. Give it the rules for subagents in [the review process](../../review-process.md). If it finds something, correct it without changing the final files, confirm that `git diff <old> <new>` is empty, and run it again.

In the feature flow, the `builder` does the rebase and the corrections. The owner of a decision rewrites it, and the `builder` commits that.

## 2. Describe

The user reads the description to decide whether to merge. Write it for someone who doesn't know the code, in at most about 150 words. Details belong in `feature.md` and the commits: link to them instead of repeating them.

The title says what the user can now do. It becomes the merge commit's.

```markdown
What the user can do now, or what is different, in one to three sentences.

**Also changes**
- Effects outside the feature or task, each in one line.

**Try before merging**
- What the user should try, and why. Only for a real risk.

**Not tested:** what nobody tried, such as iOS.

Details: `features/<feature>/feature.md`

Closes #12
```

- Leave out every part that would be empty.
- Don't list what was tested, how it was reviewed, or how the commits are divided. Passing the checks is a condition for every pull request.
- Write a line "Closes #12" for each issue that is finished completely, and for no other.

## 3. Open

Push and open it, without asking first. Give the user the link, and ask them to tell you when it is merged.
