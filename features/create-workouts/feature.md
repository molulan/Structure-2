---
name: Create workouts
area: Plan
status: built
depends_on: [create-exercises, shared/data-model, shared/design-system]
---

## Behavior
User creates workouts by selecting exercises and defining
sets for each, with targets for reps, weight and reps in reserve
(RIR). A workout is a reusable template. Workouts in a mesocycle are
separate and belong to Plan a mesocycle.

### Creating a workout
- A workout is created from where a single workout is started, in Log a
  workout. It can't be created while a workout is open. What was filled in
  before that is still there afterwards, unless the app closed in between.
- A workout can be saved once it has a name and at least one exercise, and
  every exercise has sets. Spaces around the name are removed.
- What is filled in stays when leaving the screen, until it is saved or
  discarded, or the app closes.
- If no exercises have been created, the user is told that one is needed
  first and can create it, as in "Creating an exercise while adding".

### Discarding
- What is filled in can be discarded once there is a name or an exercise.
  That empties the form. Saved workouts are not affected.

### Adding exercises
- Several exercises can be selected at once from all created ones. They
  are added to the end of the workout, in the order they were selected.
- Exercises are in one list, sorted by name and not grouped. Each has its
  name, muscle group and equipment type.
- Search matches name, muscle group and equipment type. With several
  words, such as "chest barbell", every word must match one of these.
- The list can be filtered by one muscle group, one equipment type or both.
  Only those that a created exercise has can be chosen. Together with a
  search, an exercise must match everything.
- Selected exercises stay selected while hidden by a search or filter.
- The search and filters are cleared when the list closes, also when it is
  cancelled.
- An exercise that is already in the workout can be added again. Each time
  is separate, with its own sets.
- Cancelling adds nothing.
- If the saved exercises couldn't be loaded, the user is told so where
  exercises are added, and that new ones will be kept, also when there are
  none to select. This is told until the app closes. The next start doesn't
  tell, because the unreadable file has been set aside. That they couldn't be
  loaded is also told where a single workout is started, in Log a workout.

### Creating an exercise while adding
- An exercise that is missing can be created while selecting exercises, also
  when there are none at all. What it needs and how it is saved is as in
  Create exercises.
- If a search finds nothing, also without the filters, the text searched for
  is filled in as the name and can be changed. Otherwise the name starts
  empty.
- Once saved, it is selected, after the exercises that already were. It can
  be deselected like any other. The search and filters are cleared, so that
  it isn't hidden.
- It is an exercise like all others at once. It stays when adding is
  cancelled or the workout is discarded.
- Going back without saving loses what was filled in for it. The selected
  exercises stay selected.
- If storing fails, the user is told. What was filled in and selected stays,
  and saving can be tried again.
- When the app closes, what was filled in for it and selected is lost.

### Sets
- A new exercise has no sets.
- Sets with the same targets form a group. An exercise can have several
  groups, and they can be removed, except the last one.
- Every group needs a number of sets and a rep target with its numbers.
  Weight and RIR are optional, for every rep target. Nothing is filled in
  or chosen beforehand.
- Rep target, one per group:
  - Exact: one number, such as 10.
  - Range: lowest and highest, such as 8–12.
  - AMRAP: as many reps as possible, no number.
- Changing from Exact to Range keeps the number as the lowest. Changing
  from Range to Exact keeps the lowest. Coming back from AMRAP restores
  the numbers.
- Sets and reps are whole numbers from 1 to 99. The highest of a range
  must be above the lowest.
- Weight is in kg, from 0 to 999.99 with up to two decimals. Both comma
  and period work as the decimal sign, also first: ",5" is 0.5 kg. Only a
  decimal sign is an error.
- RIR is a whole number from 0 to 10.
- Characters that don't fit are not accepted.
- Changes to the sets of an exercise can only be kept when every group is
  complete and without errors, so sets in a workout are always complete.
  They can also be cancelled. Nothing is stored until the workout is saved.

### Reordering and removing
- Exercises can be reordered when there are two or more.
- Exercises can be removed. Removing an exercise or a group of sets can be
  undone, which restores it whole.
- Undoing the removal of an exercise is possible until the form is changed,
  reordered or successfully saved. For a group of sets it is possible until
  the sets are changed again, or the changes are kept or cancelled.

### Saving
- A workout is only saved when the user confirms it.
- The user is told that it was saved, and the form is emptied. The workout
  can then be started, but doesn't start by itself.
- If storing fails, the user is told. The form stays filled in and can be
  saved again.

### Data
- Workouts are stored on the phone in `workouts.json`, in the app's
  private folder, and loaded when the app starts.
- A workout only counts as saved once it is stored.
- If the saved workouts can't be read, the file is set aside under a name
  starting with `workouts.unreadable` and new workouts are saved
  separately from it. Every unreadable file is kept; a later one never
  replaces an earlier one.
- Each workout has a permanent `id`. So does each exercise entry in it,
  because the same exercise can appear more than once. An entry refers to
  its exercise by `Exercise.id`.

### Code
- `core.rs`: the saved `Workouts` and `WorkoutForm`, which holds what is
  filled in and decides what shows. It stores through the `WorkoutStorage`
  trait. No Dioxus, like everything in `core/`. Unit tests are here.
  - `core/exercise_picker.rs`: the list to add exercises from.
  - `core/set_editor.rs`: the groups of sets as typed, with their errors.
  - `core/set_text.rs`: how sets read on a card and to screen readers.
- `storage.rs`: stores workouts in a `JsonFile` from `shared/`.
  `src/main.rs` picks it, so that is the place to swap it.
- `ui.rs`, `ui/` and `style.css`: the Dioxus screens. `CreateWorkoutPage` is
  opened by Log a workout, and says when it closes or saved one. What is filled
  in is in the `Signal<WorkoutForm>` context, so it stays. The pages in `ui/` don't
  know the form and have their own styles, so that other features can use them.
- `Workout` itself is in `shared/data_model.rs`.
- Creating an exercise while adding is `NewExercisePage` of Create exercises.

Not included: seeing, editing or deleting workouts, supersets, pounds.

## Design
`design/mockup.svg`. Colors, shared parts and what goes for every screen are
in `shared/design-system/feature.md`.

### Form
- One scrolling page, "New workout", with name, exercises, then Save. It opens
  from the page to start a single workout, which is in Log a workout.
- "‹ Start a single workout", and Back on Android, go back there without asking
  and keep everything. Once there is a name or an exercise, that page shows the
  workout as "Not saved yet", with "Continue".
- The page always opens at the top, also with "Continue".
- Save is disabled until the workout can be saved. Only tapping it saves.
- The keyboard does not open by itself. Its Done key only closes it.
- If no exercises have been created, "You need at least one exercise
  first." and "New exercise", which opens the page to create one, replace
  "Add exercises".

### Discarding
- "Discard workout" shows below Save once a name or an exercise has been added,
  also while reordering.
- It asks "Discard this workout?" and "What you have filled in will be lost."
  with "Keep editing" and "Discard". Back on Android keeps editing.
- "Discard" goes back to the page to start a single workout, without a message.

### Adding exercises
- "Add exercises" opens a full-screen list.
- Tapping a row selects it, tapping again deselects it. Selected rows
  show their number in the order they were tapped. Deselecting one
  renumbers the rest.
- The search and the filters are in one card. A filter uses the phone's own
  picker, with "All" first. Once chosen, it is bold and has a × that sets it
  back to "All".
- Above the list is how many exercises it shows, "7 exercises" or "1
  exercise".
- Without matches, "No exercises found." replaces the list and what is above
  it.
- The button at the bottom adds the selected exercises and shows how many.
  It is disabled at zero.
- Exercises already in the workout show "In workout".
- Cancel, or Back on Android, returns without adding anything.
- If saved exercises couldn't be loaded, "Couldn’t load your saved exercises."
  and "New exercises you save will be kept." show above the search. If there are
  none to select, they show on the form instead, in the place of "You need at
  least one exercise first." The same goes for a workout in Plan a mesocycle.

### Creating an exercise while adding
- "New exercise" is above the list, on the right. Without matches it is a
  button below "No exercises found.", or "Create “<search>”" if that is
  filled in as the name.
- It opens the page of Create exercises.
- Once saved, the list shows again, scrolled to the new exercise if needed.
  The same goes for the first exercise, created from the form.
- Cancel, or Back on Android, returns to where it was opened, without asking.

### Exercise cards
- Each card shows the exercise and one line per group of sets, such as
  "3 × 3–6 × 100 kg @ RIR 2". Weight and RIR are left out when not set:
  "2 × AMRAP".
- Without sets it shows "No sets yet" and "Add sets" instead of "Edit".
- Tapping the card, anywhere but the ×, opens its sets.

### Editing sets
- A full screen for one exercise. The heading of a group numbers its sets
  within the exercise: "Sets 1–3", then "Sets 4–5", or "Set 4" for a single
  set. It is just "Sets" until the number of sets in that group and the
  ones above is filled in.
- An exercise without sets opens with one empty group. "Add sets"
  adds another empty group below. In an empty group, "Choose a rep target"
  shows where the reps go.
- The × removes a group, with Undo as for exercises: "Removed sets 4–5".
  It is hidden when there is only one group.
- An empty weight or RIR shows "None".
- Fields use the number keyboard. Tapping one selects its value, so
  typing replaces it.
- After leaving a field with an error, it turns red with a message below
  until fixed: "Enter at least 1 set.", "Enter at least 1 rep.", "Enter
  the highest number of reps.", "The highest must be above the lowest."
  or "Enter a weight or leave it empty."
- If changing back to Range brings back a highest that is not above the
  lowest, it is marked straight away.
- Done is disabled while any group is incomplete or has an error, also a
  group that is still completely empty. "Fill in sets and reps to
  continue." shows above it until then.
- Done returns to the workout with the changes. Cancel, or Back on
  Android, returns without them.

### Reordering and removing
- "Reorder" shows when there are two or more exercises. It turns the
  cards into short rows with up and down buttons, and hides
  "Add exercises". "Done" brings the cards back.
- The row moved last is light amber. Up is disabled on the first row, down
  on the last.
- The × on a card removes it at once. "Removed <name>" with Undo takes
  its place for as long as Undo is possible. It stays when saving fails.

### After Save
- The keyboard closes and the page to start a single workout shows from the top,
  with "Saved <name>" and the workout as the first in its list.
- If storing fails, "Couldn’t save. Try again." appears below Save until the
  form is changed or the page is left. Save stays enabled.

### Large text and screen readers
- With large text, the fields of a group wrap instead of being cut off.
- Buttons have a text label for screen readers, such as "Move Bench press
  up".
- Screen readers read RIR as "Reps in reserve" and AMRAP as "As many
  reps as possible".

## Decisions
- "New exercise" is above the list, not its last row like other buttons that
  add something: the list is long, so it would be out of sight.
- The exercises aren't grouped by muscle group: the user finds one by name,
  or uses a filter.
- Exercises are picked in a full-screen list, not the phone's own picker
  as in Create exercises: several are added at once, and the list gets
  long enough to need search.
- Reordering uses buttons, not dragging: they work with screen readers
  and don't conflict with scrolling. Numbering the picks makes reordering
  rarely needed.
- Sets with the same targets are entered as one group, not one row per
  set, because that is how programs are written: 3 × 3–6, then 2 × 10–20.
- Sets are edited on their own screen, not in the cards, so a whole
  workout stays readable and there is room for all the fields.
- The rep target type is chosen explicitly. Letting an empty field mean
  AMRAP would hide forgotten values.
- Nothing is filled in beforehand. Suggested values could end up in a
  workout without the user having chosen them.
- Weight is optional, because of bodyweight exercises and because people
  may not know their weight for a new exercise.
- Weights are stored in whole grams, because decimals such as 22.35 can't
  be stored exactly otherwise.
- Saving a workout doesn't start it, so that one can also be prepared
  beforehand.
- Going back keeps what is filled in, and only "Discard workout" removes it, as
  in Plan a mesocycle: a workout takes long to fill in, so leaving must be safe.
