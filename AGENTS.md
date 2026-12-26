# Structure — Strength Training App

## Tech
Rust + Dioxus mobile app.

## Worktrees
Work only in a worktree made with `scripts/worktree new <feature>/<change>`.
If you are in the main folder, create one before changing files.

## Commits
- Each commit is one logical change that builds and passes its tests.
- Before opening a pull request, fold fixes into the commit they belong to.

## Feature files
Every feature lives in `features/<name>/` with a `feature.md`.

### Before changing a feature
- Read its `feature.md`. Follow the spec. Check decisions
  before undoing or reworking anything.
- Check `design/` for the current design. If there is no design,
  create one before writing code. The design must be approved
  before implementation starts.

### Design
- Every feature must have a design before code is written.
- Designs live in `features/<name>/design/` as visual files only
  (mockups, screenshots, SVGs). Do not create design.md files.
- Layout and interaction details belong in the spec section
  of `feature.md`. The mockup shows what it looks like,
  the spec says how it behaves.
- Reference the design in `feature.md` under "Current design".
- The design must be shown to the user for approval before
  implementation begins. Do not skip this step.

### After changing a feature
- Update the spec to match what the code does now.
- Add a decision only if you chose between alternatives
  and the reason isn't obvious.
- Remove any decision that no longer applies.
- Commit `feature.md` with the code.

### Verification
- This is a mobile app. Features must be verified on a mobile
  target (iOS simulator or Android emulator), not just desktop.
- Note in the commit what was tested and on which target.

### Architecture
- Separate logic from UI. Each feature has a thin UI layer
  on top of a framework-independent API/core layer.
- The core layer holds state, validation and business rules.
  It must not import any UI framework (no Dioxus in core).
- The UI layer only calls the core API and renders.
- This lets the UI framework be swapped without rewriting logic.

### Rules
- Each feature folder is self-contained. Use other features
  only through clear interfaces.
- Cross-feature decisions go in `shared/decisions.md`.
- Design files in `design/` show the current state only.
  Replace, don't accumulate.
