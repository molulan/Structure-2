---
name: Log a workout
area: Execute
status: planned
depends_on: [create-exercises, create-workouts, shared/data-model]
---

## Spec
User logs weight, reps and reps-in-reserve for each set during a workout.
Sets are edited inline. Saving is explicit.
A saved set can be edited but never deleted, only marked skipped.
Changing a set triggers autoregulation for the next session.

## Decisions
- Sets are only logged within a workout, so there is no separate feature
  for logging a set. Many rules for a set need the workout around it, such
  as weights filled in from other sets.

## Current design
(none yet)
