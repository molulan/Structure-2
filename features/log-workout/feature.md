---
name: Log a workout
area: Execute
status: planned
depends_on: [create-exercises, create-workouts, shared/data-model]
---

## Behavior
User does a saved workout and logs weight, reps and reps in reserve
(RIR) for each set.

### Choosing a workout
- Any saved workout can be started. It then is the open workout.
- Without saved workouts, the user is told that one is needed first and
  can go to Create workouts.
- If the saved workouts couldn't be loaded, the user is told so. Workouts
  saved since then can be started. Without any, the user can go to Create
  workouts.
- Only one workout can be open. Another can't be started until it is
  finished or discarded.

### The open workout
- Has the exercises of the workout in the planned order, with one entry
  per set: "3 × 8–12" gives three sets, numbered 1 to 3. An exercise that
  is in the workout twice is there twice.
- Exercises and sets can be logged in any order.
- Changes here never change the saved workout.
- An exercise that couldn't be found when the workout was started, because
  the saved exercises couldn't be read, can still be logged. The user sees
  that it is unknown.

### Values of a set before it is logged
- Reps are empty. The target is a number, a range or AMRAP.
- RIR is filled in with the planned RIR, or empty if none is planned.
- Weight is filled in with that of the nearest logged set above it in
  the same exercise entry that has the same planned weight. Having no
  planned weight counts as the same. If there is no such set, it is the
  planned weight, or empty if none is planned.
  - Example: three sets are planned at 100 kg and one at 80 kg. After
    logging set 1 with 95 kg, sets 2 and 3 have 95 and set 4 has 80.
  - After logging a set without a weight, the next sets with the same
    planned weight are empty too.
- The weight of an added set is that of the set directly above it, logged
  or not, also when that changes. It is empty if there is no set above it,
  or if the weight there has an error.
- A weight the user typed is never replaced this way. Emptying the weight
  counts as typing: it stays empty.

### Logging a set
- A set is only logged when the user confirms it, with the values it has
  then, including any that were typed but not logged.
- With an exact target, confirming logs the target if no reps are typed.
- With a range, with AMRAP and for added sets, reps must be typed. Until
  then the set can't be logged.
- After emptying the reps, the target counts again.
- Weight and RIR are optional.
- Reps are a whole number from 0 to 99. 0 is a failed attempt.
- Weight is in kg, from 0 to 999.99 with up to two decimals. What can be
  typed and what is an error is as in Create workouts. A set with an
  error can't be logged.
- RIR is a whole number from 0 to 10, or none.

### Changing a logged set
- A logged set can be changed until the workout is finished.
- As soon as a value is changed, the set is no longer logged and the
  values logged before no longer count. Only selecting a value changes
  nothing. The set has to be confirmed again, also if the old value was
  put back.
- If storing that the set is no longer logged fails, it stays logged and
  the logged values come back.
- A logged set can also be made not logged without changing a value.
- A set that is no longer logged behaves like any other set that isn't
  logged. Its targets stay, and its values stay as if typed, also reps
  that were logged from the target without typing.
- Weights filled in from that set follow the rule above again, as if it
  was never logged.

### Adding and deleting sets
- A set can be added at the end of an exercise. It has no targets, and its
  reps and RIR are empty.
- Any set can be deleted, logged or not, until the workout is finished.
  An exercise can also be deleted, with all its sets.
- Deleting can be undone. That restores everything, including logged
  values.
- Undo is possible until something else is logged, made not logged, added
  or deleted, the workout is finished or discarded, or the app closes.
  Typing in a set that isn't logged doesn't affect it.
- The sets below a deleted set are renumbered.
- An exercise whose last set is deleted stays, and sets can be added to
  it.

### Finishing
- A workout can be finished once at least one set is logged.
- Sets that aren't logged are left out of the finished workout. A set with
  typed values that aren't confirmed is not logged.
- A finished workout can't be changed.

### Discarding
- The open workout can be discarded at any time. Nothing of it is kept,
  including logged sets.

### Leaving and coming back
- The open workout stays open when leaving the screen or closing the app,
  for any length of time.
- Logged, added and deleted sets are still there after the app closes.
- Values that are typed but not logged stay when switching screens. They
  are lost when the app closes, also for a set that was logged before it
  was changed: it has its targets again.

### Saving
- Starting, logging, undoing a logged set, adding, deleting, restoring,
  finishing and discarding are each stored on the phone right away, and
  only count once stored.
- If storing fails, the user is told. Nothing changes and typed values
  stay, except when changing a logged set, as described there.

### Data
- The open workout and all finished ones are stored on the phone in
  `logged-workouts.json`, in the app's private folder. Finished ones are
  kept for autoregulation and statistics.
- A started workout has a permanent `id`, the `Workout.id`, the times it
  was started and finished, and a copy of the plan when it started: the
  workout's name, its exercises with their names, and their targets.
  Deleting sets doesn't change that copy.
- Times are stored in UTC, as whole seconds since 1970. Weights are in
  grams, as in Create workouts.
- Each logged set has its weight, reps and RIR, and refers to the
  exercise entry and the planned set it belongs to. An added set has no
  planned set. Which set was logged last is stored too.
- If the file can't be read, it is set aside under a name starting with
  `logged-workouts.unreadable`, as in Create workouts, and never replaced.
  New workouts are kept. The user isn't told, also not when a workout was
  open.

Not included yet: swapping, adding or reordering exercises during a
workout, supersets as a special type of set, seeing or changing finished
workouts, telling that logged workouts couldn't be read, showing previous
results, rest timer, notes, warm-up sets, logging for an earlier date,
pounds.
Adjusting targets belongs to Autoregulation, choosing the workout for the
day to Build mesocycle.

## Decisions
- Sets are only logged within a workout, so there is no separate feature
  for logging a set. Many rules for a set need the workout around it, such
  as weights filled in from other sets.
- Done logs the muted target only when it is one number. A range is met by
  several numbers, so choosing one would store reps nobody confirmed and
  mislead autoregulation, which later sets exact targets itself.
- Sets are deleted, not marked skipped: nothing uses that a set was
  skipped. The copy of the plan still allows comparing planned with done.
- The plan is copied when a workout starts, so later changes to the
  workout don't change what was planned that day. Exercise names are
  copied too, so results keep them if the saved exercises can't be read.
- Each set is stored when it is logged, not at the end, so a dead phone
  or closed app loses no logged sets.
- A logged set can go back to not logged, because Done is easily tapped on
  the wrong set, and deleting and adding it again would lose its targets.
- Changing a logged set makes it not logged at once, instead of keeping the
  old values until Done: those are known to be wrong by then, and must not
  end up in the finished workout.
- The user isn't told when the logged workouts can't be read, because
  nothing here shows which ones are missing. That message belongs on the
  page with finished workouts, once it exists.
- Previous results aren't shown: they take space from today's goal, and
  autoregulation will build them into the targets.
