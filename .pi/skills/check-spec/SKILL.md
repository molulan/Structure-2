---
name: check-spec
description: Check that a built feature does what the Behavior section of its feature.md says. Used by feature-reviewer.
---

# Check against the spec

- Go through the Behavior section of `feature.md` statement by statement and find the code that does it. Report what is missing or different, and what is extra: in neither Behavior nor Design.
- Try the edges: limits, empty and invalid input, undo, cancel, leaving halfway, failed saves, damaged files.
- Compare all of `feature.md` with the version the user approved. Report every change of meaning since then.
- Check the decisions against [decisions and issues](../../decisions-and-issues.md): each still applies and gives a reason that isn't obvious, and what is temporary names an open issue. Run `scripts/check-issues` with the issues this branch works on.
- Check that it agrees with `shared/decisions.md` and with the specs of the features it touches.
