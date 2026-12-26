---
name: Create exercises
area: Plan
status: built
depends_on: [shared/data-model]
---

## Spec
User creates exercises with a name, primary muscle group
and equipment type. Exercises are reusable across workouts
and mesocycles.

### Form
- One scrolling screen: the form, then the list of exercises.
- All fields are required. Save is disabled until they are filled.
  Spaces around the name are removed.
- Muscle group and equipment type are picked from fixed lists,
  defined with `Exercise` in `shared/data_model.rs`, using the
  phone's own picker.
- The keyboard does not open by itself. Its Done key only closes it.

### Saving
- Only tapping Save saves.
- The keyboard closes, the form clears and "Saved <name>" appears
  below the button until any field is changed.
- If storing fails, "Couldn’t save. Try again." appears there instead.
  The form stays filled in and Save stays enabled. The message goes when
  a field is changed or a save succeeds.
- One line is always reserved for that message, so the list only
  moves when a long name makes it wrap.
- The new exercise is tinted in the list for about 2 seconds.

### List
- "Your exercises" with their number, newest first. Each row shows
  the name, muscle group and equipment type. Long names wrap.
- When empty: "Exercises you save appear here."
- If saved exercises can't be loaded: "Couldn’t load your saved
  exercises. New exercises you save will be kept." It replaces the empty
  text and stays above the list until the app closes. The next start
  shows no message, because the unreadable file has been set aside.
- Rows are not tappable.

### Appearance
- Light or dark follows the phone, also while the app is open.
- Text follows the phone's text size setting. On Android a change
  shows the next time the app starts.
- Text contrast is at least 4.5:1 and field borders at least 3:1.
- The content is at most 480 px wide and stays inside the safe areas.

### Data
- Exercises are stored on the phone in `exercises.json`, in the app's
  private folder, and loaded when the app starts.
- An exercise is added to the list only once it is stored.
- If the file cannot be read, the list starts empty and the file is set
  aside under a name starting with `exercises.unreadable`. Every
  unreadable file is kept; a later one never replaces an earlier one.
- Each exercise has a permanent `id`. Other features store that id to
  refer to an exercise.
- Other features read exercises from the `Signal<Exercises>` context.
  Only saving the form adds to it.

### Code
- `core.rs`: the `Exercises` list and `ExerciseForm`, which holds the
  fields, validates, saves and decides which messages show and
  which exercise is tinted.
  It stores through the `ExerciseStorage` trait.
  No Dioxus. Unit tests are here.
- `storage.rs`: stores exercises in a `JsonFile` from `shared/`.
  `src/main.rs` picks it, so that is the place to swap it.
- `ui.rs` and `style.css`: the Dioxus screen. It shows core state and
  passes input to core. Closing the keyboard and how long the tint lasts
  are handled here. Colors, text sizes and messages come from `shared/`.
- `Exercise` itself is in `shared/data_model.rs`.

Not included yet: editing, deleting, duplicate-name checks.

## Decisions
- Muscle group and equipment type are fixed lists, not free text,
  so other features can group exercises reliably.
- The pickers are the phone's own, not custom bottom sheets: they are
  familiar, work with screen readers and need no extra code.
- `Exercise` stays in `shared/`, not in `core.rs`, because workouts,
  logging and statistics use it too.
- Storage is one JSON file rewritten on each save, not a database: the
  list is small and always read whole.
- Ids are random, not counted up, so the id of a deleted exercise can
  never be reused by another one.

## Current design
`design/mockup.svg`. Built in `ui.rs` and `style.css`.
