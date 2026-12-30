---
name: Create exercises
area: Plan
status: built
depends_on: [shared/data-model, shared/design-system]
---

## Behavior
User creates exercises with a name, primary muscle group
and equipment type. Exercises are reusable across workouts
and mesocycles.

### Creating an exercise
- All fields are required. The exercise can't be saved until they are
  filled in. Spaces around the name are removed.
- Muscle group and equipment type are picked from fixed lists,
  defined with `Exercise` in `shared/data_model.rs`.

### Saving
- An exercise is only saved when the user confirms it.
- The user is told that it was saved, and the form is emptied.
- If storing fails, the user is told. The form stays filled in and can be
  saved again.

### List
- Shows all saved exercises, newest first, with their number. Each has its
  name, muscle group and equipment type.
- If saved exercises can't be loaded, the user is told so, and that new
  ones will be kept, until the app closes. The next start doesn't tell,
  because the unreadable file has been set aside.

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
  Only creating an exercise adds to it, here or while adding exercises in
  Create workouts or Plan a mesocycle.

### Code
- `core.rs`: the `Exercises` list and `ExerciseForm`, which holds the
  fields, validates, saves and decides which messages show and
  which exercise is tinted.
  It stores through the `ExerciseStorage` trait.
  No Dioxus. Unit tests are here.
- `storage.rs`: stores exercises in a `JsonFile` from `shared/`.
  `src/main.rs` picks it, so that is the place to swap it.
- `ui.rs` and `style.css`: the Dioxus screen, and `NewExercisePage` to create
  an exercise from another feature. They show core state and
  pass input to core. Closing the keyboard and how long the tint lasts
  are handled here. Colors, text sizes and messages come from `shared/`.
- `Exercise` itself is in `shared/data_model.rs`.

Not included: editing, deleting, duplicate-name checks.

## Design
`design/mockup.svg`. Colors, shared parts and what goes for every screen are
in `shared/design-system/feature.md`.

### Form
- One scrolling screen: the form, then the list of exercises.
- Save is disabled until all fields are filled in. Only tapping it saves.
- The muscle group and equipment type use the phone's own picker.
- The keyboard does not open by itself. Its Done key only closes it.

### After Save
- The keyboard closes and "Saved <name>" appears below the button until
  any field is changed.
- If storing fails, "Couldn’t save. Try again." appears there instead, and
  Save stays enabled. The message goes when a field is changed or a save
  succeeds.
- One line is always reserved for that message, so the list only
  moves when a long name makes it wrap.
- The new exercise is light amber in the list for about 2 seconds.

### List
- "Your exercises". Long names wrap. Rows are not tappable.
- When empty: "Exercises you save appear here."
- If saved exercises can't be loaded: "Couldn’t load your saved
  exercises. New exercises you save will be kept." It replaces the empty
  text and stays above the list until the app closes.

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
