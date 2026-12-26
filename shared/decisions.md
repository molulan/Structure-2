# Shared decisions

Decisions that apply across multiple features.

## UI and logic separation
Logic and state live in a framework-independent core layer.
The UI layer is a thin wrapper that calls the core and renders.
Reason: ability to swap the UI framework (e.g. Dioxus to something else)
without rewriting business logic.
