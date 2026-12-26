---
name: check-spec
description: Check that a built feature does what its feature.md says. Used by feature-reviewer.
---

# Check against the spec

- Go through `feature.md` statement by statement and find the code that does it. Report what is missing, different or extra.
- Try the edges: limits, empty and invalid input, undo, cancel, leaving halfway, failed saves, damaged files.
- Compare `feature.md` with the version the user approved. Report every change of meaning since then.
- Check the decisions too: each still applies, and gives a reason that isn't obvious.
- Check that it agrees with `shared/decisions.md` and with the specs of the features it touches.
