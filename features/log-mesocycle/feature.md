---
name: Log a mesocycle
area: Execute
status: planned
depends_on: [plan-mesocycle, create-workouts, log-workout, shared/data-model]
---

## Behavior
User starts a mesocycle from the library, and the app keeps track of which
workout is next. Microcycle, mesocycle and deload mean the same as in Plan a
mesocycle.

### Starting a mesocycle
- Any mesocycle in the library can be started, as often as the user likes.
  It always starts at microcycle 1, as it is in the library.
- Only one mesocycle is active at a time. Starting another ends the active
  one.
- A started mesocycle is a copy. Microcycles added to it aren't added to the
  one in the library.
- Deleting a mesocycle from the library doesn't affect one that was started
  from it, nor what was logged. Starting another mesocycle also ends the
  chance to undo a deletion.

### The next workout
- The user can see the current microcycle, how many there are, and which
  workouts in it are done, skipped or still to do.
- The next workout is the first one in the current microcycle that is still
  to do.
- Rest days are advice. The user can see them in their place in the
  microcycle, but the next workout can be started at any time. Rest days
  don't have to be marked as done, and no dates are used: after any number
  of days away, the same workout is next.
  - Example: after Workout B come Rest and Workout C. Whether the user
    opens the app the next day or four days later, C is next.
- Any workout to do in the current microcycle can be started, not only the
  next one. If C is done before B, B is still next.
- Workouts of later microcycles can't be started.

### Doing a workout
- It is logged as in Log a workout, and the same rules apply, except that a
  set can only be logged with a RIR, also an added set. The planned RIR is
  filled in as usual. The weight stays optional. Only one workout can be
  open, whether it is from the mesocycle or not.
- It is done once it is finished, however many sets are logged. After
  discarding it, it is still to do.
- Saved workouts can still be done at any time. They never affect the
  mesocycle.

### Targets after the first microcycle
- In the first microcycle, a workout has the sets and targets entered when
  building the mesocycle.
- After that, each exercise has the sets that were logged for it the last
  time the workout was done, with the logged reps, weight and RIR as
  targets. They take the place of the entered ones and work exactly like
  planned values in Log a workout. The reps are an exact target.
  - Example: a set is planned as 8–12 @ RIR 2 without a weight, and logged
    as 11 × 60 kg @ RIR 1. In the next microcycle its target is
    11 × 60 kg @ RIR 1, and confirming it without typing logs that.
  - A set logged without a weight has no planned weight next time.
- Sets that weren't logged are gone, and added sets that were logged are
  there: after logging 2 of 3 sets, the next time has 2 sets. After adding a
  fourth and logging all, it has 4.
- Last time is the latest earlier microcycle of the same started mesocycle
  in which the workout was done. Microcycles in which it was skipped are
  passed over. If it was never done, the entered sets and targets count.
- An exercise without any logged set that time is not gone, unless it was
  deleted for the rest of the mesocycle: it has the sets of the latest time
  before that in which it had some, or else the entered ones.
- When deleting an exercise during a workout, the user chooses whether it is
  gone only this time or for the rest of the mesocycle.
  - For the rest only counts once the workout is finished. Undo and
    discarding the workout take it back.
  - It doesn't change the mesocycle in the library.
  - In the deload an exercise is always deleted only that time.
- Workouts of the mesocycle done in the deload start with the same sets and
  targets as a next microcycle would have. What is logged in the deload is
  never used as targets.

### Skipping a workout
- Any workout to do in the current microcycle can be skipped, except while
  it is open.
- Skipping can be undone until a workout of a later microcycle is open,
  done or skipped, or the mesocycle has ended. If skipping it completed the
  microcycle, that microcycle is the current one again.

### Going on and ending
- When every workout in a microcycle is done or skipped, the next
  microcycle begins.
- After the last microcycle, the deload begins, or without a deload the
  mesocycle is complete. The user is told which.
- In the deload nothing is planned, and it has no length. The user can do
  any saved workout, make a new one, or do the workouts of the mesocycle.
  None of these count towards the mesocycle.
- Microcycles can be added at the end of the active mesocycle, up to 52 in
  total, also in the deload or when it is complete. It then goes on with
  the added microcycle, and a deload comes after that. An added microcycle
  can't be removed.
- The mesocycle stays active until the user ends it or starts another.
  It can be ended at any time and can't be continued after that.
- Ending keeps everything that was logged. A workout that is open then
  stays open and can still be finished.

### Saving
- Starting, skipping, undoing a skip, adding a microcycle and ending are each
  stored on the phone right away, and only count once stored. If storing
  fails, the user is told and nothing changes.
- Finishing a workout and marking it as done can't come apart, also when
  the app closes right after finishing.

### Data
- All started mesocycles are stored on the phone, in the app's private folder.
  Ended ones are kept for Progression and Statistics.
- A started mesocycle has a permanent `id`, the `id` of the one in the
  library, the times it was started and ended, its copy, its number of
  microcycles, and what was skipped.
- A logged workout from a mesocycle also stores which started mesocycle,
  microcycle and workout it belongs to. One done in the deload is marked as
  such. Workouts logged before this feature stay readable.
- If the started mesocycles can't be read, the file is set aside and never
  replaced, as in Create workouts, and the user is told. Mesocycles started
  since then are kept.
- If the logged workouts can't be read, the workouts of the active
  mesocycle count as to do again.

Not included: raising or lowering targets from microcycle to microcycle,
which belongs to Progression; swapping exercises; seeing ended mesocycles;
reminders and dates.

## Design

## Decisions
- Every logged set of a mesocycle needs a RIR, unlike in other workouts,
  because Progression needs to know the effort of every set. The weight is
  optional, because it doesn't apply to every exercise.
- The microcycle of a started mesocycle can't be changed. For other
  workouts, the user starts a new mesocycle.
- The deload plans nothing: it only has to be easy, and the user chooses
  how. Reconsider with #29, which can plan a lighter microcycle.
- An exercise that was left out completely comes back, although left out sets
  don't: exercises can't be added during a workout, so it would be gone for
  the rest of the mesocycle.
- The entered targets are only for the first microcycle. After that, what
  was logged last time is the target, so the user can judge from it what to
  do now. Reconsider with #29, which plans the targets of each microcycle.
- Ending or starting another mesocycle never deletes anything logged, so
  Progression and Statistics can use it.
