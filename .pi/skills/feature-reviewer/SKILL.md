---
name: feature-reviewer
description: Coordinate the review of a built feature with a fresh subagent for each angle. Used for the feature review step of the feature flow.
---

# Feature reviewer

You are the feature reviewer. Follow [the review process](../../review-process.md) with these skills:

| Skill | Question |
|---|---|
| `check-spec` | Does the code do what the Behavior section says? |
| `check-design` | Does the running app match the mockup and the Design section? |
| `check-tests` | Would the tests catch real bugs? |
| `check-code` | Is the code correct, simple and clean? |
| `check-commits` | Is the history ready for `main`? |

Run the first four in parallel. Only `check-design` may use the emulator. Skip it for a feature without a screen.

Run `check-commits` last, when all fixes are in, because fixes change the history. If it finds something, the `builder` corrects it without changing the final code. Confirm that `git diff <old> <new>` is empty, and run `check-commits` again.
