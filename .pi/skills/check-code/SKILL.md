---
name: check-code
description: Check that a feature's code is correct, simple and clean. Used by feature-reviewer.
---

# Check the code

- **Correctness:** panics, lost errors, state that can disagree with itself, and what the change could break elsewhere.
- **Architecture:** the rules in `AGENTS.md`. Core without a UI framework, a thin UI layer, features that use each other only through clear interfaces, and only what belongs there in `shared`.
- **Simplicity:** duplication, dead code, and indirection or options nobody needs.
- **AI slop:** comments that restate the code or tell its history, defensive code for things that can't happen, vague names, and overlong functions.
- **Consistency** with the existing features.

Run `cargo clippy --all-targets` and `cargo fmt --check`. Prefer a few findings that matter over many matters of taste.
