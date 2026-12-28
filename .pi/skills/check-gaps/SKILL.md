---
name: check-gaps
description: Check that a feature's spec and design can be built without guessing. Used by plan-reviewer.
---

# Check for gaps

Read `feature.md` and the mockup as if you had to build them without asking anyone. Report every place where you would have to guess:

- states nobody describes: empty, one, many, first use, very long text
- limits, units and what counts as invalid input
- what happens on an error, on undo or cancel, and when the app closes halfway
- what is stored, and what other features need from it
- statements that can be read in two ways, or that no test could check
- anything that is "for later" without an issue, see [decisions and issues](../../decisions-and-issues.md)
