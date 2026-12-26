# Structure — Strength Training App

## Tech
Rust + Dioxus mobile app.

## Feature files
Every feature lives in `features/<name>/` with a `feature.md`.

### Before changing a feature
- Read its `feature.md`. Follow the spec. Check decisions
  before undoing or reworking anything.
### After changing a feature
- Update the spec to match what the code does now.
- Add a decision only if you chose between alternatives
  and the reason isn't obvious.
- Remove any decision that no longer applies.
- Commit `feature.md` with the code.

### Rules
- Each feature folder is self-contained. Use other features
  only through clear interfaces.
- Cross-feature decisions go in `shared/decisions.md`.
