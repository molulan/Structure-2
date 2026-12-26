# Shared decisions

Decisions that apply across multiple features.

- Android uses our own manifest, `android/AndroidManifest.xml`, set in
  `Dioxus.toml`. With Dioxus's default one the app crashes when the phone
  changes theme or text size, and never shows its dark colors.
- Files the app saves go in `app_data_dir()` from `shared/app_data.rs`.

## UI and logic separation
Logic and state live in a framework-independent core layer.
The UI layer is a thin wrapper that calls the core and renders.
Reason: ability to swap the UI framework (e.g. Dioxus to something else)
without rewriting business logic.
