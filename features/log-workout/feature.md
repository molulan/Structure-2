---
name: Log a workout
area: Execute
status: built
depends_on: [create-exercises, create-workouts, shared/data-model, shared/design-system]
---

## Behavior
User does a saved workout and logs weight, reps and reps in reserve
(RIR) for each set.

### Choosing a workout
- Any saved workout can be started. It then is the open workout.
- If the one the user looks for doesn't exist, it can be created here, as in
  Create workouts, and then started.
- Without saved workouts, the user is told that one is needed first.
- If the saved workouts couldn't be loaded, the user is told so. Workouts
  saved since then can be started.
- If the saved exercises couldn't be loaded, the user is told so here too,
  until the app closes, because the exercises of saved workouts are then
  unknown.
- Only one workout can be open. Another can't be started or created until it
  is finished or discarded.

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
- Added sets follow the same rules as planned ones.
- A weight the user typed is never replaced this way. Emptying the weight
  counts as typing: it stays empty.

### Logging a set
- A set is only logged when the user confirms it, with the values it has
  then, including any that were typed but not logged.
- With an exact target, confirming logs the target if no reps are typed.
- With a range, with AMRAP and without a target, reps must be typed. Until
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
- A set can be added at the end of an exercise. It gets the same targets as
  the set directly above it, planned or added, and keeps them. Without a set
  above it, it has no targets, and everything is empty.
  - Example: three sets are planned as 8 × 100 kg @ RIR 2, and set 3 is
    logged as 7 × 95 kg @ RIR 1. An added set 4 has the target 8, 95 kg and
    RIR 2.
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
  kept for Progression and Statistics.
- A started workout has a permanent `id`, the `Workout.id`, the times it
  was started and finished, and a copy of the plan when it started: the
  workout's name, its exercises with their names, and their targets.
  Deleting sets doesn't change that copy.
- Times are stored in UTC, as whole seconds since 1970. Weights are in
  grams, as in Create workouts.
- Each logged set has its weight, reps and RIR, and refers to the
  exercise entry and the planned set it belongs to. An added set has no
  planned set, but the targets it got are stored. Which set was logged last
  is stored too.
- If the file can't be read, it is set aside under a name starting with
  `logged-workouts.unreadable`, as in Create workouts, and never replaced.
  New workouts are kept. The user isn't told, also not when a workout was
  open, unless a mesocycle is active: see Log a mesocycle.

### Code
- `core.rs`: `WorkoutLog`, with the open and finished workouts, what is
  typed and what is open on the screen. It stores through the
  `LoggedWorkoutStorage` trait. No Dioxus, like everything in `core/`.
  - `core/typed.rs`: the values of sets, with what is typed or filled in.
  - `core/start.rs`: how to create a workout from the list to start one.
  - `core/view.rs`: what the screen of the open workout shows.
  - `core/text.rs`: how values, exercises and questions read on screen and
    to screen readers.
  - `core/test_utils.rs`: what the tests of these files share.
- `storage.rs`: stores everything in a `JsonFile` from `shared/`.
  `src/main.rs` picks it, so that is the place to swap it.
- `ui.rs`, `ui/` and `style.css`: the Dioxus screens, which are Train and the
  pages over it. The page of the open workout stays rendered while Train shows,
  so it is where it was left. `shared/back.rs` makes Back on Android close what
  is open.
- `LoggedWorkouts` itself is in `shared/data_model.rs`, for Progression
  and Statistics.
- Creating a workout is `CreateWorkoutPage` of Create workouts. The list also
  reads its `WorkoutForm` from the context, to show what isn't saved yet.

Not included: swapping, adding or reordering exercises during a
workout, supersets as a special type of set, seeing or changing finished
workouts, telling that logged workouts couldn't be read when no mesocycle is
active, showing previous results, rest timer, notes, warm-up sets, logging
for an earlier date, pounds.
Adjusting targets belongs to Progression, choosing the workout for the day
to Log a mesocycle.

## Design
`design/mockup.svg`. A set that goes to plan takes one tap.

### Choosing a workout
- What else Train shows is in the design of Log a mesocycle.
- Without an open workout, Train has "Start a single workout", which opens a
  page with that title. "‹ Train", or Back on Android, goes back to Train.
- The page always opens at the top, also when coming back from Create workouts.
- The page lists all saved workouts, newest first. Each shows its name and its
  exercises. Tapping one starts it and opens it.
- Above the list is how many workouts there are, "3 workouts" or "1 workout",
  and on the right "New workout", which opens Create workouts.
- Without saved workouts: "You need a workout first." and "New workout" as a
  button.
- If the saved workouts couldn't be loaded, "Couldn’t load your saved
  workouts." shows until the app closes. Workouts saved since then are
  listed below it. Without any, "New workout" shows there as a button.
- If the saved exercises couldn't be loaded, "Couldn’t load your saved
  exercises." shows until the app closes, also without saved workouts.
- A workout that is being created has a card with "Not saved yet", its name and
  "Continue", in the place of the number of workouts and "New workout". Without
  a name it is called "New workout". Without saved workouts, the card replaces
  "You need a workout first." and the button.
- The card only shows once the workout has a name or an exercise. If the only
  exercise of a workout without a name was removed, there is no card, but "New
  workout" still opens it with Undo.
- After saving a workout, "Saved <name>" shows until the page is left, or "New
  workout" or "Continue" is tapped.
- Below the title come, in this order: "Couldn’t load your saved workouts.",
  "Couldn’t load your saved exercises.", "Saved <name>", and then the card or the
  number of workouts.

### The open workout
- A page of its own, without the tabs. It shows the workout's name and its
  exercises.
- "‹ Train", and Back on Android, go to Train without asking. Train then has a
  card with "Workout in progress", the workout's name, "4 of 11 sets done" and
  "Continue", and no "Start a single workout". The sets are counted as they
  are there now, all exercises together. One is "0 of 1 set done", and none
  "No sets".
- "Continue" opens the workout where it was left.
- When the app starts while a workout is open, it shows the workout, not Train.
  Coming back to the app while it still runs shows what the user left.
- Values are always in the order reps, weight, RIR. One rep is "1 rep".
- Each set shows its values and has its own Done, which shows whether the
  set is logged. An empty weight or RIR shows as "–", and so do the reps
  of a set without a target. Other empty reps show the target muted: "10",
  "8–12" or "AMRAP".
- In the current set, every value the app filled in is muted too: weight
  and RIR as planned, and a weight taken over from a set above. A value is
  no longer muted once it is typed or picked, also if it stays the same.
  In a set that is or was logged, no value is muted.
- The muted target comes back when the reps are emptied. After the app was
  closed, the values of a set that isn't logged are muted again.
- Sets that aren't current show all their values in grey.
- An exercise that couldn't be found shows as "Unknown exercise".

### Folding exercises
- An exercise folds to its name and a summary. Tapping it opens or folds
  it. Several can be open at once.
- The summary of a folded exercise is:
  - the planned sets, as on the cards in Create workouts, such as
    "3 × 10 × 22.5 kg @ RIR 2", with one line per group of sets. This is
    while no set is logged and none was added or deleted;
  - otherwise "1 of 3 sets done", counting the sets that are there now;
  - "3 sets done" or "1 set done" once all are logged;
  - "No sets" when all are deleted.
- An open exercise shows "1 of 3", or "No sets".
- After starting a workout, or after the app was closed, only the
  exercise with the current set is open.
- When the last unlogged set of an exercise is logged, that exercise folds.
- When the current set moves to another exercise, that exercise opens.
- Deleting never folds an exercise, so Undo stays visible. Undo brings a
  deleted exercise back open or folded, as it was, but open if it gets the
  current set.

### The current set
- At most one set in the workout is current. Only that set shows fields.
- It starts as the first set. After logging any set, it is the first set
  that isn't logged in the same exercise, or else in the next exercise
  that has one, continuing from the top after the last exercise.
- Tapping a value in another set makes that set current, with that value
  selected or, for RIR, its choices open.
- When the current set changes, it scrolls into view if needed.
- Making a logged set not logged makes it the current set.
- When the current set is deleted, the next is chosen as after logging.
- After the last set of the workout is logged, no set is current.
- An added set only becomes current if there is no current set or the
  current one is logged. The same goes for a restored set that isn't
  logged; of a restored exercise it is the first such set.
- After the app was closed, it is chosen as after logging, from the set
  logged last. If that set is gone or no longer logged, it is the first
  set of the workout that isn't logged.

### Logging a set
- "Done" on a set logs it, also on one that isn't current. Tapping Done on
  a logged set makes it not logged, without asking.
- If reps must still be typed, Done logs nothing, makes the set current
  and goes to the reps field.
- While the weight has an error, Done logs nothing, makes the set current
  and goes to the weight field, or first to the reps if they are missing
  too. The error stays visible when another set becomes current.
- Tapping a field with a value selects it, so typing replaces it.
  Changing a value takes no more steps than filling in an empty one.
- Typing, the number keyboard, the decimal sign and how the weight error
  shows are as in Create workouts.
- RIR is picked, not typed, below "How many reps did you have left?": 5,
  4, 3, 2, 1, 0 or "None". "6+" shows 10 to 6 instead, and "5–0" goes
  back. The choices open where the current value is. They stay on one line
  on a phone that is 360 px wide.
- Picking a RIR or tapping elsewhere closes the choices. Such a tap does
  nothing else, also on a button: tapping Done then doesn't log the set.
- After logging a set, if the next current set is in the same exercise and
  its reps must still be typed, its reps field is selected and the keyboard
  opens. The keyboard never opens by itself otherwise.
- The keyboard's Done key only closes it and doesn't log the set.

### Adding and deleting sets
- "Add set" is always available in an open exercise.
- Swiping a set to the left shows "Delete", and tapping that deletes the
  set. Swiping the name of an exercise, open or folded, does the same for
  the exercise. Swiping alone never deletes.
- Swiping back or tapping elsewhere hides "Delete". Such a tap does
  nothing else, also on a button. "Delete" shows in one place at a time.
- Screen readers get the actions "Delete set 2" and "Delete Bench press"
  instead of swiping.
- Tapping "Delete" deletes a set at once, without asking. The same goes for
  an exercise without logged sets.
- For an exercise with logged sets it asks "Delete <exercise>?" and "The 2
  sets you logged will be deleted too." (or "The set you logged") with
  "Keep exercise" and "Delete exercise".
- After deleting, "Removed set 2" or "Removed <exercise>" with Undo takes
  its place for as long as Undo is possible. Folding doesn't affect it.

### Finishing
- "Finish workout" is disabled until the workout can be finished.
- When all sets are logged, it finishes at once.
- Otherwise it asks "Finish workout?" and "3 sets aren’t logged and will
  be left out." (or "1 set isn’t logged and will be left out.") with "Back
  to workout" and "Finish workout".
- Then Train shows from the top, with "Finished <name>" until a workout
  is started or the app closes. Log a mesocycle says what else ends it.

### Discarding
- With logged sets it asks "Discard this workout? The 2 sets you logged
  will be lost." (or "The set you logged") with "Keep workout" and
  "Discard workout". Without logged sets it doesn't ask.
- Then Train shows from the top, without a message.

### Back on Android
- Back closes a question without finishing, discarding or deleting. It
  also closes the RIR choices or hides "Delete". Only when none of these
  is open does it go to Train.

### When storing fails
- "Couldn’t save. Try again." appears directly below what was tapped or
  changed. For starting and discarding it says "Couldn’t start this
  workout. Try again." and "Couldn’t discard this workout. Try again."
  If it was after a question, the question closes first and the
  message is below what opened it.
- The message goes when something is typed or stored, or the page is left.

### Appearance
- Colors, shared parts and what goes for every screen are in
  `shared/design-system/feature.md`. Texts for screen readers follow
  Create workouts.
- With large text the fields of a set wrap, so nothing is cut off. That
  layout only has to work until #17.
- "Finish workout" is grey while disabled, then black, and amber once all
  sets are logged. The circle of the current set is amber, or grey while Done
  wouldn't log the set, because reps or a valid weight are needed. "Add
  set" is grey because it is rarely needed.
- RIR choices get stronger in color the harder the set was: 0 is the
  strongest, in the light and the dark theme.
- "None" has no mark when RIR is empty, unlike a chosen number: it empties
  the value, and the "–" above already shows that.

## Decisions
- "Start a single workout" opens a page instead of showing the workouts on
  Train, because the next workout of a mesocycle comes first there. Single
  workouts would compete with it.
- The open workout has no tabs, so nothing distracts from training.
- "New workout" is above the list, as "New exercise" is in Create workouts, so
  that it isn't out of sight below a long list.
- Sets are only logged within a workout, so there is no separate feature
  for logging a set. Many rules for a set need the workout around it, such
  as weights filled in from other sets.
- Done logs the muted target only when it is one number. A range is met by
  several numbers, so choosing one would store reps nobody confirmed and
  mislead Progression, which later sets exact targets itself.
- RIR is filled in but reps are not: RIR is the goal to aim for and easy to
  hit, while reps vary from day to day.
- A weight is taken over between sets with the same planned weight, even if
  their reps or RIR differ. In a mesocycle the targets are what was logged
  last time, so reps and RIR often differ from set to set, and the weight
  would have to be changed on each one.
- What the app filled in is muted, also weight and RIR, so it is clear
  which values the user entered.
- Sets are deleted, not marked skipped: nothing uses that a set was
  skipped. The copy of the plan still allows comparing planned with done.
- No workout can be created while one is open, because Train is for what the
  user does now.
- The plan is copied when a workout starts, so later changes to the
  workout don't change what was planned that day. Exercise names are
  copied too, so results keep them if the saved exercises can't be read.
- Each set is stored when it is logged, not at the end, so a dead phone
  or closed app loses no logged sets.
- A logged set can go back to not logged, because Done is easily tapped on
  the wrong set. Deleting it and adding another would put that one at the
  end, with the targets of the set above it.
- Several exercises can be open at once, so supersets can be logged
  without a special type of set.
- The keyboard opens by itself only within the same exercise, where the
  user is about to type reps anyway. Going to another exercise often means
  walking and setting up first.
- Changing a logged set makes it not logged at once, instead of keeping the
  old values until Done: those are known to be wrong by then, and must not
  end up in the finished workout.
- Deleting is behind a swipe, not a visible button, because it is rarely
  needed and would take space from logging.
- The user is only told that the logged workouts can't be read while a
  mesocycle is active, because nothing else shows which ones are missing.
  Otherwise that message belongs on the page with finished workouts.
  Reconsider with #13.
- Previous results aren't shown: they take space from today's goal, and
  Progression will build them into the targets.
