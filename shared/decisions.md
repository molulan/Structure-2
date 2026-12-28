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

## Look: shared colors, text sizes and messages
`shared/style.css` holds the colors, light and dark, the text size unit
`--pt` and the look of messages, so all screens match. `shared/ui.rs`
has the components. Everything else about a screen stays in its feature.

The accent there looks too much like the red for errors. Log a workout and
the tab bar have a new color scheme, meant for the whole app: see
"Appearance" in `features/log-workout/feature.md`. The other screens keep the
old one until #8.

Text fields use `TextField` from there, not `input` with a `value`: that
writes the text back after every key, which moves the cursor and loses
fast keys.

## Storage: JSON files
Each feature stores through its own trait, such as ExerciseStorage, and
uses `JsonFile` from `shared/json_file.rs` for it.
They are simple, and enough until we need queries across features. The
traits make it possible to swap in SQLite or another backend then.

## Navigation: temporary tab bar
A tab bar at the bottom switches between Log, Workouts and Exercises, in
that order, so that all can be reached. The app always starts on Log. It
is a shared component and only exists until the main flow of the app is
decided. Reconsider with #16. Mockup: `shared/design/tab-bar.svg`.
It is built in `shared/tab_bar.rs` and used only by `src/main.rs`.

It belongs to no feature. Feature specs and mockups leave it out, and
screens must work without it, so it can be removed without changing them.

## Weights: kg only
All weights are entered and shown in kg, because the only user so far
uses kg. Reconsider with #19, when other people use the app.
