# Shared decisions

Decisions that apply across multiple features.

- Feature code lives next to its `feature.md` in `features/<name>/`,
  not under `src/`, so each feature folder is self-contained.
  `src/main.rs` includes it with `#[path]`.
- Android uses our own manifest, `android/AndroidManifest.xml`, set in
  `Dioxus.toml`. With Dioxus's default one the app crashes when the phone
  changes theme or text size, and never shows its dark colors.
- Files the app saves go in `app_data_dir()` from `shared/app_data.rs`.

## UI and logic separation
Logic and state live in a framework-independent core layer.
The UI layer is a thin wrapper that calls the core and renders.
Reason: ability to swap the UI framework (e.g. Dioxus to something else)
without rewriting business logic.

## Look: shared colors, text sizes and messages
`shared/style.css` holds the colors, light and dark, the text size unit
`--pt` and the look of messages, so all screens match. `shared/ui.rs`
has the components. Everything else about a screen stays in its feature.

Text fields use `TextField` from there, not `input` with a `value`: that
writes the text back after every key, which moves the cursor and loses
fast keys.

## Storage: JSON files for now
Each feature stores through its own trait, such as ExerciseStorage, and
uses `JsonFile` from `shared/json_file.rs` for it.
Simple starting point. The traits make it swappable to SQLite
or another backend when needed (e.g. when queries or
relationships between features grow complex).

## Navigation: temporary tab bar
A tab bar at the bottom switches between Exercises and Workouts, so that
both can be reached. It is a shared component and only exists until the
main flow of the app is decided. Mockup: `shared/design/tab-bar.svg`.
It is built in `shared/tab_bar.rs` and used only by `src/main.rs`.

It belongs to no feature. Feature specs and mockups leave it out, and
screens must work without it, so it can be removed without changing them.

## Weights: kg only
All weights are entered, stored and shown in kg for now.
