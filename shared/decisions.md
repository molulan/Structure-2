# Shared decisions

Decisions that apply across multiple features.

- Feature code lives next to its `feature.md` in `features/<name>/`,
  not under `src/`, so each feature folder is self-contained.
  `src/main.rs` includes it with `#[path]`.
- Android uses our own manifest, `android/AndroidManifest.xml`, set in
  `Dioxus.toml`. With Dioxus's default one the app crashes when the phone
  changes theme or text size, and never shows its dark colors.
- It also uses our own `android/MainActivity.kt`, so that Back can close
  what is open on a screen. Screens use it through `shared/back.rs`.
- Files the app saves go in `app_data_dir()` from `shared/app_data.rs`.

## UI and logic separation
Logic and state live in a framework-independent core layer.
The UI layer is a thin wrapper that calls the core and renders.
Reason: ability to swap the UI framework (e.g. Dioxus to something else)
without rewriting business logic.

## Look: shared design system
All screens use the colors, parts and rules in
`shared/design-system/feature.md`.

## Storage: JSON files
Each feature stores through its own trait, such as ExerciseStorage, and
uses `JsonFile` from `shared/json_file.rs` for it.
They are simple, and enough until we need queries across features. The
traits make it possible to swap in SQLite or another backend then.

## Navigation: Train and Plan
How the tabs look and work is in `shared/design-system/feature.md`.
The app has two tabs, Train and Plan, and opens on Train, or on the open
workout if there is one. That is only when it starts: coming back to the app
while it still runs shows what the user left. Switching between the tabs loses
nothing that is filled in.
- Train is for what the user does now: the open workout, the next workout of
  the active mesocycle, and "Start a single workout". Without an active
  mesocycle, one can be started here.
- Plan has only mesocycles, the main feature of the app.
- Single workouts, those outside a mesocycle, are behind "Start a single
  workout". They are created there too, when the one the user looks for
  doesn't exist. They have no place in Plan, because they aren't a plan.
- Exercises have no place of their own. They are created from the list to
  pick exercises from, because that is where one turns out to be missing.

## Weights: kg only
All weights are entered and shown in kg, because the only user so far
uses kg. Reconsider with #19, when other people use the app.
