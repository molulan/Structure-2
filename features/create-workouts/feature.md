---
name: Create workouts
area: Plan
status: planned
depends_on: [create-exercises, shared/data-model]
---

## Spec
User creates workouts by selecting exercises and defining
sets for each, with targets for reps, weight and reps in reserve
(RIR). A workout is a reusable template assigned to training
days in a mesocycle.

### Getting here
- A tab bar at the bottom switches between Exercises and Workouts.
- What is filled in stays when switching tabs, until it is saved or
  discarded, or the app closes.

### Form
- One scrolling screen: name, exercises, Save, then the list of workouts.
- Save is disabled until there is a name, at least one exercise, and
  every exercise has sets. Spaces around the name are removed.
- The keyboard does not open by itself. Its Done key only closes it.
- If no exercises have been created, "You need at least one exercise
  first." and "Create an exercise", which opens the Exercises tab,
  replace "Add exercises".

### Cancel
- Shows at the top once a name or an exercise has been added.
- Asks "Discard this workout?" with "Keep editing" and "Discard". Back on
  Android keeps editing.
- "Discard" empties the form and scrolls to the top. Saved workouts are
  not affected.

### Adding exercises
- "Add exercises" opens a full-screen list of all created exercises,
  grouped by muscle group and sorted by name within each group. Groups
  without exercises are left out.
- Tapping a row selects it, tapping again deselects it. Selected rows
  show their number in the order they were tapped. Deselecting one
  renumbers the rest.
- Search matches name, muscle group and equipment type. Selected
  exercises stay selected while hidden by a search. Without matches:
  "No exercises found."
- The button at the bottom adds the selected exercises to the end of the
  workout in that order, and shows how many. It is disabled at zero.
- Exercises already in the workout show "In workout" and can be added
  again. Each time makes a separate card with its own sets.
- Cancel, or Back on Android, returns without adding anything.

### Exercise cards
- Each card shows the exercise and one line per group of sets, such as
  "3 × 3–6 × 100 kg @ RIR 2". Weight and RIR are left out when not set:
  "2 × AMRAP".
- A new exercise has no sets. Its card shows "No sets yet" and "Add sets"
  instead of "Edit".
- Tapping the card, anywhere but the ×, opens its sets.

### Editing sets
- A full screen for one exercise. Sets with the same targets form a
  group. The heading of a group numbers its sets within the exercise:
  "Sets 1–3", then "Sets 4–5". It is just "Sets" until the number of
  sets in that group and the ones above is filled in.
- An exercise without sets opens with one empty group. "Add sets"
  adds another empty group below. In an empty group nothing is
  filled in and no rep target is chosen; "Choose a rep target" shows
  where the reps go.
- The × removes a group, with Undo as for exercises. It is hidden when
  there is only one group.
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
  and period work as the decimal sign.
- RIR is a whole number from 0 to 10.
- Every group needs a number of sets and a rep target with its numbers.
  Weight and RIR are optional, for every rep target. Empty shows "None".
- Fields use the number keyboard. Tapping one selects its value, so
  typing replaces it. Characters that don't fit are not accepted.
- After leaving a field with an error, it turns red with a message below
  until fixed: "Enter at least 1 set.", "Enter at least 1 rep.", "Enter
  the highest number of reps." or "The highest must be above the lowest."
- Done is disabled while any group has a required field missing or an
  error, also a group that is still completely empty. "Fill in sets and
  reps to continue." shows above it until then. So sets on a card
  are always complete.
- Done returns to the workout with the changes. Cancel, or Back on
  Android, returns without them. Nothing is stored until the workout is
  saved.

### Reordering and removing
- "Reorder" shows when there are two or more exercises. It turns the
  cards into short rows with up and down buttons, and hides
  "Add exercises". "Done" brings the cards back.
- The row moved last is tinted. Up is disabled on the first row, down on
  the last.
- The × on a card removes it at once. "Removed <name>" with Undo takes
  its place until the form is changed, saved or reordered. Undo restores
  the exercise with its sets.

### Saving
- Only tapping Save saves.
- The keyboard closes, the form clears and the screen scrolls to the top.
  "Saved <name>" appears below the button until the form is changed.
- If storing fails, "Couldn’t save. Try again." appears there instead.
  The form stays filled in and Save stays enabled.
- One line is always reserved for that message.
- The new workout is tinted in the list for about 2 seconds.

### List
- "Your workouts" with their number, newest first. Each row shows the
  name and the exercises in order. Long text wraps.
- When empty: "Workouts you save appear here."
- If saved workouts can't be loaded: "Couldn’t load your saved
  workouts. New workouts you save will be kept."
- An exercise that no longer exists shows as "Missing exercise".
- Rows are not tappable.

### Appearance
- Colors, text sizes, contrast, width and safe areas follow
  Create exercises.
- Buttons, including icons, are at least 44 × 44 px to tap and have a
  text label for screen readers, such as "Move Bench press up".
- With large text, the fields of a group wrap instead of being cut off.
- Screen readers read RIR as "Reps in reserve" and AMRAP as "As many
  reps as possible".

### Data
- Workouts are stored on the phone and loaded when the app starts.
- A workout is added to the list only once it is stored.
- Each workout has a permanent `id`. So does each exercise entry in it,
  because the same exercise can appear more than once. An entry refers to
  its exercise by `Exercise.id`.

Not included yet: editing or deleting workouts, supersets, pounds.

## Decisions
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
- Cancel empties the form instead of going back, because the form is on
  the tab itself. Once other screens exist, it should also go to another
  page. It asks first, because a workout takes long to fill in.

## Current design
`design/mockup.svg`. Approved, not built yet.
