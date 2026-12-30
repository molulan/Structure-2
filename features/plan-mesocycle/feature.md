---
name: Plan a mesocycle
area: Plan
status: built
depends_on: [create-exercises, create-workouts, shared/data-model]
---

## Behavior
User plans a training period of several weeks and keeps it in a library.

- A **microcycle** is a series of workouts and rest days in a fixed order,
  such as Workout A, Workout B, Rest, Workout C, Rest.
- A **mesocycle** repeats one microcycle a set number of times. A deload,
  an easy period, can follow.

### Building a mesocycle
- Required: a name, a microcycle with at least one workout, and the number of
  microcycles. These start empty. Spaces around the name are removed.
- A deload follows, unless the user chooses otherwise.
- A mesocycle has 1 to 52 microcycles. That number is its length, without the
  deload. They are always called microcycles, never weeks.
- A microcycle has 1 to 31 workouts and rest days in total, in any order.
  A new one is added at the end.
- A workout can be duplicated within the microcycle. The duplicate goes
  directly after the original and is a separate workout: changing one doesn't
  change the other.
- Workouts and rest days can be moved and removed. Removing can be undone
  until something else is changed, the mesocycle is saved or the app closes.

### Workouts in a mesocycle
- They are made in the mesocycle and belong to it. They aren't in the list
  of saved workouts, and saved workouts can't be put in a mesocycle.
- A workout needs at least one exercise, and every exercise needs sets with
  a rep target and RIR. The weight is optional.
- A workout can have a name, such as "Monday: Chest, Shoulders,
  Triceps". It is only text: nothing happens on that day of the week.
  Without a name it is called "Workout 1", "Workout 2" and so on, by its
  place among the workouts of the microcycle.
- Everything else about exercises, sets, values and their limits is as in
  Create workouts, also creating an exercise while adding exercises. That
  exercise stays when the mesocycle is discarded.
- Undoing the removal of an exercise is also no longer possible once the app
  closes.
- An exercise that can't be found, because the saved exercises couldn't be
  read, stays with its sets, and the user sees that it is unknown. Its sets
  can still be changed, it can be deleted, and the mesocycle can be saved. It
  keeps referring to the same exercise, also when stored again.
- Every microcycle has the same workouts with the same exercises. The
  sets and targets entered here are for the first microcycle. Those for
  later ones can't be entered.

### Unfinished mesocycle
- What is filled in stays when leaving the screen and when the app closes,
  until it is saved or discarded. When the app closes, changes to an
  exercise's sets that aren't confirmed are lost, and so are exercises that
  are selected but not added, and an exercise being created.
- There is one unfinished mesocycle at a time. There is none while nothing is
  filled in or changed, also when everything filled in was cleared again.
- Discarding it doesn't affect saved mesocycles.

### Library
- Saved mesocycles are kept in a library. The user can see what is in each
  of them and delete it. They can't be changed.
- Deleting can be undone until another mesocycle is saved or deleted, or
  the app closes.

### Saving
- Saving, discarding, deleting and restoring are each stored on the phone right
  away, and only count once stored. If storing fails, the user is told and
  nothing changes. What was filled in stays.
- A saved mesocycle is never also still unfinished, also when the app closes
  while saving.
- If the unfinished mesocycle can't be stored, the user is told and can go
  on, but it may be lost when the app closes.

### Data
- The library and the unfinished mesocycle are stored on the phone, in the
  app's private folder.
- Each mesocycle has a permanent `id`. So does each workout in it, and each
  exercise entry in a workout, as in Create workouts.
- If they can't be read, the file is set aside and never replaced, as in
  Create workouts, and the user is told. New mesocycles are kept.

### Code
- `core.rs`: `Planner`, which holds the library and the mesocycle being built,
  and stores them through the `MesocycleStorage` trait. No Dioxus, like
  everything in `core/`.
  - `core/draft.rs`: what is filled in, how it changes and what is missing.
  - `core/text.rs`: names and counts. `core/tests.rs`: the unit tests.
- `storage.rs`: stores the library in `mesocycles.json` and the unfinished
  mesocycle in `unfinished-mesocycle.json`. `src/main.rs` picks the files.
  They are separate, so that storing what is typed can't damage the library.
  An unfinished mesocycle has the id it is saved with. If the app closes
  between storing the two, that id is in both, and only the saved one counts.
- `ui.rs`, `ui/` and `style.css`: the Dioxus screens. What is typed is stored
  half a second later, because storing on every key is slow. All other
  changes are stored right away.
- The exercise list and the set editor are `ExercisePickerPage` and
  `SetEditorPage` of Create workouts.
- `Mesocycle` itself is in `shared/data_model.rs`.

Not included: starting a mesocycle and everything after that, which belongs to
Log a mesocycle; planning microcycles that differ from each other;
changing saved mesocycles; adding saved workouts to a mesocycle; reminders and
dates.

## Design
`design/mockup.svg`. The user works the plan out while building it, so the
overview shows what every day already has, and nothing filled in is lost by
leaving. Colors, buttons, fields, messages and questions follow the design
system in `shared/`.

### Plan
- Lists the saved mesocycles, newest first. Each shows its name, its length,
  whether a deload follows, and its number of workouts.
- "New mesocycle" is amber while the list is empty, otherwise black.
- An empty list says "You have no mesocycles yet.", but not next to an
  unfinished mesocycle, "Removed <name>" or a message that something couldn't
  be loaded.
- An unfinished mesocycle has a card at the top with "Not saved yet", its name
  and "Continue", in the place of "New mesocycle". Without a name it is called
  "New mesocycle".
- After saving, Plan shows from the top with "Saved <name>", until a
  mesocycle is begun, opened, continued or deleted.

### Overview
- "‹ Plan", and Back on Android, leave without asking and keep everything.
- A new workout doesn't open. Once the page is longer than the screen, it
  scrolls when a day is added, so that "+ Workout" and "+ Rest day" stay where
  they were.
- "+ Workout", "+ Rest day" and "Duplicate" are disabled at 31 days.
- A workout shows its name and the names of all its exercises, never cut off.
  Tapping it opens it. Tapping a rest day does nothing.
- ··· opens a menu with "Duplicate" and "Delete", for a rest day only
  "Delete".
- A duplicate is tinted until something else is changed.
- Deleting a workout with exercises asks "Delete <name>?" and "Its 3 exercises
  will be deleted too." (or "Its 1 exercise") with "Keep workout" and "Delete
  workout". A workout without exercises and a rest day are deleted at once.
  "Removed <name>" with Undo takes the place of any of them.
- "Reorder" shows with two or more days and works as in Create workouts. The
  exercises stay visible below the names, because unnamed workouts and
  duplicates look the same otherwise. Save and "Discard mesocycle" stay too.
- Below "Microcycle" is "The workouts and rest days that repeat.", and as soon
  as there is a day the number of days and workouts instead, also while
  reordering: "7 days · 6 workouts". One is "1 day" and "1 workout".
- The keyboard never opens by itself. The number of microcycles uses the
  number keyboard.

### Saving and discarding
- Save has a black line until everything is filled in, then it is amber.
  Nothing says what is missing until Save is tapped.
- Tapping it too early saves nothing. Everything missing or wrong turns red
  where it is, and a message shows below Save:
  - one thing: "Enter a name.", "Add a workout.", "Add exercises to
    <workout>.", "Add sets to <exercise> in <workout>.", "Enter the
    number of microcycles." or "Enter 1 to 52 microcycles.";
  - more: "Fill in what is marked in red."
- What is marked in red:
  - an empty name or number: the line of its field;
  - no workout: the line below "Microcycle", which becomes "Add a workout.";
  - a workout without exercises: "No exercises yet";
  - exercises without sets: "<exercise> has no sets" below the exercises of the
    workout, with a line for each. In the workout, their "No sets yet" is red.
- What is marked goes back to normal when it is filled in. The message goes
  when anything is changed.
- A number that isn't from 1 to 52 is marked after leaving the field, with
  "Enter 1 to 52 microcycles." below it. An empty field is only marked after
  tapping Save.
- "Discard mesocycle" asks "Discard this mesocycle?" and "What you have filled
  in will be lost." with "Keep editing" and "Discard". Then Plan shows. If there
  is no unfinished mesocycle, it goes to Plan without asking.

### A workout
- What isn't said here works as in Create workouts. There is no Save or "Discard
  workout": "‹ New mesocycle" and Back return to the overview at the place it
  was left, with everything kept.
- The title is "Workout 1" and so on, also when it has a name.
- Below "Exercises" is the number of exercises and sets, "3 exercises · 9
  sets", as soon as there is an exercise.
- All exercises are in one card, each with its name and one line per group of
  sets, or "No sets yet". Tapping an exercise opens its sets.
- ··· on an exercise opens a menu with "Delete". It asks first if the exercise
  has sets: "Delete <exercise>?" and "Its 3 sets will be deleted too." (or
  "Its 1 set") with "Keep exercise" and "Delete exercise".
- An exercise that can't be found shows as "Unknown exercise", here, in the
  overview and in a saved mesocycle.
- In the sets, RIR is empty instead of "None" and has to be filled in: "Enter
  a RIR." and "Fill in sets, reps and RIR to continue."

### A saved mesocycle
- One page with every day in order, and every exercise with its sets.
  Nothing on it can be changed.
- "Start mesocycle" stays below what scrolls: see Log a mesocycle.
- "Delete mesocycle" is at the end of the page. It asks "Delete <name>?" and "Its 6
  workouts will be deleted too." (or "Its 1 workout") with "Keep mesocycle" and
  "Delete mesocycle". Then Plan shows, with "Removed <name>" and Undo in its
  place in the list.

### When storing fails
- "Couldn’t save. Try again." shows below Save, below "Delete mesocycle" or
  below Undo, whichever was tapped. A question closes first. It goes when that
  is tapped again, when the page is left, and below Save when anything is
  changed.
- "Couldn’t discard this mesocycle. Try again." shows below "Discard mesocycle"
  in the same way.
- "Couldn’t keep this. It may be lost when the app closes." stays at the
  bottom of the overview and the workout until storing works again.
- "Couldn’t load your saved mesocycles." shows until the app closes.
  If the unfinished one couldn't be read: "Couldn’t load your unfinished
  mesocycle."

### Large text and screen readers
- As in Create workouts. Rows wrap, also "+ Workout" and "+ Rest day", so nothing
  is cut off.

## Decisions
- Workouts have an order, not weekdays or dates, so a missed day needs no
  rescheduling.
- Workouts in a mesocycle are separate from saved workouts. Their targets
  are meant to be changed by Progression, while a saved workout stands on
  its own.
- RIR is required here but not for saved workouts. Performance varies from day
  to day, so effort is the best goal to plan. The weight is optional, because
  it doesn't apply to every exercise.
- Targets for later microcycles can't be entered by hand, because
  Progression is meant to set them.
- An unfinished mesocycle is kept when the app closes, unlike the form in
  Create workouts, because it takes much longer to fill in.
- The deload is only a choice here, without a plan for it: it only has to be
  easy, and the user chooses how. Reconsider with #29, which can plan a
  lighter microcycle.
- The name, length and deload are above the microcycle, because the user
  starts by defining the mesocycle.
- "+ Workout" doesn't open the new workout, so the user can first add the right
  number of workouts and rest days and then fill them in.
- The user goes from one workout to another through the overview. Reconsider
  with #30, if going straight there is missed.
- Save can be tapped before everything is filled in, unlike in Create
  workouts: what is missing can be out of sight, but shouldn't be pointed out
  before the user tries to save.
- "+ Workout", "+ Rest day" and "+ Add exercises" are the last row of the card
  they add to, as in Log a workout, so Save is the only button that stands
  out.
- The workout screen looks different from Create workouts, because it follows
  the rows of the overview. Reconsider with #31, which gives Create workouts
  the same look.
- Deleting asks first when exercises or sets go with it, although it can be
  undone, so that it works as in Log a workout.
