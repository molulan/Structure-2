---
name: Plan a mesocycle
area: Plan
status: planned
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

Not included: starting a mesocycle and everything after that, which belongs to
Log a mesocycle; planning microcycles that differ from each other;
changing saved mesocycles; adding saved workouts to a mesocycle; reminders and
dates.

## Design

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
