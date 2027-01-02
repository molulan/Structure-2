---
name: check-fit
description: Check that a planned feature fits the existing app and can be built as described. Used by plan-reviewer.
---

# Check the fit

- It agrees with `shared/decisions.md`, the data model, and the specs of the features it depends on or affects.
- What it needs from other features exists, or is part of the plan.
- Every change to another feature is needed for this one. List those that aren't, so the user can keep them or make them an issue.
- It can be built as described with the tools in `AGENTS.md`. Try anything doubtful in a small experiment outside the repo.
- Data already saved on the user's phone still works.
- It looks and works like the existing screens, unless the spec or design gives a reason.
- Nothing is needlessly complicated. Name a simpler way that does the same for the user.
