---
name: check-tests
description: Check that a feature's tests would catch real bugs. Used by feature-reviewer.
---

# Check the tests

- For each rule in `feature.md` that can be tested, find the test that fails when the rule is broken. Report the important ones without one.
- In a copy, plant realistic bugs in the core and storage code, one at a time, and run the tests. Report which survive.
- Pay most attention to losing the user's data: saving everything, failed saves, and still reading files saved by earlier versions.
- Report tests that pass with broken code, only repeat the implementation, or check trivia.
- Name logic in the UI layer that should move to core so that it can be tested.
