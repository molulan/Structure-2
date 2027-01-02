---
name: Log a mesocycle
area: Execute
status: built
depends_on: [plan-mesocycle, create-exercises, create-workouts, log-workout, shared/data-model]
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
  from it, nor what was logged.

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
  next one. If C is done before B, B is still next. A skipped one can be
  started too, but is never next.
- Workouts of later microcycles can't be started.

### Doing a workout
- It is logged as in Log a workout, and the same rules apply, except that a
  set can only be logged with a RIR, also an added set. The planned RIR is
  filled in as usual. The weight stays optional. Only one workout can be
  open, whether it is from the mesocycle or not.
- It is done once it is finished, however many sets are logged. After
  discarding it, it is still to do.
- What a workout belongs to is decided when it is started: the microcycle or
  the deload that was current then. That stays so if another begins or a
  microcycle is added while it is open.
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
  - A weight is taken over from a set above if these targets have the same
    weight, even if reps or RIR differ. Example: the targets are
    11 × 60 kg @ RIR 2, 10 × 60 kg @ RIR 1 and 9 × 55 kg @ RIR 1. After
    logging set 1 with 62.5 kg, set 2 has 62.5 and set 3 still has 55.
- An exercise that is in a workout twice has its own sets and targets each
  time. Deleting one of the two leaves the other.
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
- Only the next workout can be skipped, and not after it has begun, unless
  it was discarded. The one after it that is still to do is then next, and
  can be skipped too.
  - Example: A is next, and the user wants to do C today. They start C, and
    A is still next. They can't skip C before A and B are done or skipped.
- A skipped workout of the current microcycle can still be started. It stays
  skipped until it is finished, and also after discarding it. Once finished,
  it is done.
- Skipping can't be undone.
- Workouts of a microcycle that is over can't be started anymore, also not
  skipped ones. So skipping the last workout to do can't be taken back.
  - Example: A is skipped, then B and C are done. The next microcycle begins,
    and A stays skipped.
- A workout that is open when its microcycle ends can still be finished, and
  counts in that microcycle.
  - Example: A is skipped, then started. While it is open, the user skips C,
    the last one to do. The next microcycle begins, and finishing A makes it
    done in the one before.

### Going on and ending
- When every workout in a microcycle is done or skipped, the next
  microcycle begins.
- After the last microcycle, the deload begins, or without a deload the
  mesocycle is complete. The user is told which.
- The deload works like one more microcycle, with the same workouts and rest
  days: they are next, done or skipped by the same rules. The user is told to
  go easy, but how is up to them. When every workout in it is done or
  skipped, the mesocycle is complete, or goes on with microcycles added
  since the deload began.
- Microcycles can be added at the end of the active mesocycle, up to 52 in
  total without the deload, also in the deload or when it is complete. An
  added microcycle can't be removed.
  - Before the deload has begun, the added microcycle comes before it.
  - During the deload, the deload goes on as it was, and the added microcycle
    begins after it. When the mesocycle is complete, it begins at once.
  - A mesocycle has one deload at most: none comes after microcycles that
    were added during or after it.
  - Example: a mesocycle of 8 microcycles is in its deload, and the user adds
    one. After the deload comes microcycle 9, with the targets from
    microcycle 8. Then the mesocycle is complete.
- The mesocycle stays active until the user ends it or starts another.
  It can be ended at any time and can't be continued after that.
- Ending keeps everything that was logged. A workout that is open then
  stays open and can still be finished. Its sets still need a RIR, and an
  exercise can then only be deleted for that time. The same goes for an open
  workout whose started mesocycle can't be read.

### Saving
- Starting, skipping, adding a microcycle and ending are each stored on the
  phone right away, and only count once stored. If storing fails, the user
  is told and nothing changes.
- Finishing a workout and marking it as done can't come apart, also when
  the app closes right after finishing.

### Data
- All started mesocycles are stored on the phone, in the app's private folder.
  Ended ones are kept for Progression and Statistics.
- A started mesocycle has a permanent `id`, the `id` of the one in the
  library, the times it was started and ended, its copy with the names of its
  exercises, its number of microcycles, after which microcycle the deload
  began, and which workouts were skipped in which microcycle or in the
  deload. With the names, it is still readable if the saved exercises can't
  be read.
- A logged workout from a mesocycle also stores which started mesocycle,
  microcycle and workout it belongs to. One done in the deload is marked as
  such. Workouts logged before this feature stay readable.
- It also stores which exercises were deleted in it for the rest of the
  mesocycle, already while it is open. So finishing and deleting can't come
  apart, and it is still known after the app closes.
- If the started mesocycles can't be read, the file is set aside and never
  replaced, as in Create workouts, and the user is told. Mesocycles started
  since then are kept.
- If the logged workouts can't be read, the workouts of the active
  mesocycle count as to do again, except that skipped ones stay skipped. The
  user is told so until the app closes or another mesocycle is started,
  because their progress seems gone. Without an active mesocycle they aren't
  told, as in Log a workout.

### Code
- `core.rs`: `MesocycleLog`, with all started mesocycles, what is unfolded and
  what is asked. It stores through the `StartedMesocycleStorage` trait. No
  Dioxus, like everything in `core/`.
  - `core/progress.rs`: what is done, current and next, and the targets of a
    workout. All of it is worked out from what is stored each time, so finishing
    a workout is one write.
  - `core/view.rs`: what Train and the page of the mesocycle show.
  - `core/text.rs`: how counts and questions read. `core/tests.rs`: the unit
    tests.
- What a workout belongs to and what was deleted in it is in
  `logged-workouts.json`, through `WorkoutLog` of Log a workout. That also logs
  and finishes the workouts of a mesocycle.
- After which microcycle the deload began is only stored once a microcycle is
  added during or after it. Until then it is after the last one.
- `storage.rs`: stores everything in `started-mesocycles.json`, one file, so
  ending a mesocycle and starting another is one write. `src/main.rs` picks it.
- `ui.rs`, `ui/` and `style.css`: Train and its pages. The pages to start and log
  a workout are `WorkoutPages` of Log a workout. `StartMesocyclePage` is the
  `SavedPage` of Plan a mesocycle with "Start mesocycle". `src/main.rs` gives it
  to Plan, so that Plan doesn't depend on this feature.
- `StartedMesocycle` itself is in `shared/data_model.rs`, for Progression and
  Statistics.

Not included: raising or lowering targets from microcycle to microcycle,
which belongs to Progression; swapping exercises; seeing ended mesocycles;
reminders and dates.

## Design
`design/mockup.svg`. Opening the app shows the next workout, and one tap starts
it. The mesocycle is the title of Train, and the card below it is only about the
current microcycle, so the two are easy to tell apart. Colors, buttons,
messages and questions follow the design system in `shared/`. What isn't said
here works as in Log a workout and Plan a mesocycle.

### Without an active mesocycle
- Train lists the mesocycles of the library, newest first, as in Plan. Tapping
  one opens the same page as in Plan, but with "‹ Train" and without "Delete
  mesocycle".
- With an empty library, "Plan a mesocycle" opens a new mesocycle in Plan, or
  the unfinished one.
- "Ended <name>", or "Finished <name>" after "Finish mesocycle", shows until a
  mesocycle or workout is started or the app closes. It replaces "Finished
  <workout>".

### Starting a mesocycle
- "Start mesocycle" stays at the bottom of the page of a saved mesocycle, in
  Plan too, while the workouts scroll behind it.
- Then Train shows from the top, with the first workout as the next one, and
  Plan is back at its list. "Finished <workout>", "Couldn’t load your active
  mesocycle." and "Couldn’t load your logged workouts." are gone.
- It only asks first if the active mesocycle still has workouts to do in its
  microcycles or its deload. When it is complete, starting ends it without a
  question.
- If the active mesocycle was started from the same one, it asks "Restart
  <name>?" instead, with "Stay in microcycle 3" and "Restart".
- In the deload these questions say "It’s in the deload and can’t be continued
  ...", "... can’t return to the deload" and "Stay in the deload".
- In microcycle 1, "Restart <name>?" says "You start again with the first
  microcycle. What you logged is kept.", with "Don’t restart" and "Restart".

### Train
- The name opens the page of the mesocycle, "This microcycle" unfolds or folds
  the card. The whole line and the bar can be tapped.
- The bar has a piece for each workout, in order, without rest days. A done one
  is green, the next one amber, and a skipped one is only a thin line. The
  others are grey. With many workouts the pieces and the space between them get
  smaller, but the bar always fits.
- When the mesocycle is complete, the bar has a green piece for each
  microcycle and one for the deload, also if workouts were skipped.
- Next to it is "1 of 4 workouts", or "0 of 1 workout" if there is only one. As
  soon as one is skipped it is "1 done · 1 skipped", also with 0 done.
- The card is folded after starting a mesocycle, when a microcycle begins and
  after the app was closed. Otherwise it stays as it was left.
- Unfolded, it shows every workout and rest day in order, with the next workout
  in its place among them.
- Tapping a workout unfolds its exercises with their targets and "Start
  workout", which is black: only the button of the next workout is amber.
  Several can be unfolded at once. Tapping a done workout, a rest day or the
  next workout does nothing.
- Sets next to each other with the same targets are one line. After the first
  microcycle there are often several lines for an exercise.
- Unfolding scrolls so that "Start workout" is visible, if there is room.
- A skipped workout says "Skipped" in place of its exercises. Tapping it
  unfolds it like the others.

### While a workout is open
- If it is the next workout, started in the current microcycle or deload,
  "Workout in progress", "4 of 9 sets done" and "Continue" take the place of
  "Next workout", its exercises and "Start workout".
- Any other open workout has that card at the top of Train, above the name of
  the mesocycle or "No active mesocycle". That includes one that was started in
  a microcycle that is over. The next workout then has no button, but can still
  be skipped.
- Other workouts can be unfolded, but have no "Start workout". "Start a single
  workout" isn't there.

### After a workout
- "Finished <name>" shows below the name of the mesocycle until a workout or
  mesocycle is started, the mesocycle is ended or the app closes.
- If it completed a microcycle or the deload, "Microcycle 2 is complete" or "The
  deload is complete" is below it, unless the mesocycle is complete now.

### Skipping
- "Skip" doesn't ask, and there is no message or Undo. The card shows the next
  workout, and the skipped one says "Skipped" in the list.
- Only skipping the last workout to do asks "Skip <name>?", with "Don’t skip"
  and "Skip workout". The text is:
  - "Microcycle 3 begins, and you can’t go back to microcycle 2.";
  - "The deload begins, and you can’t go back to microcycle 6.";
  - "The mesocycle is then complete, and you can’t go back to microcycle 8.", or
    "... to the deload.";
  - in the deload, if a microcycle was added: "Microcycle 7 begins, and you can’t
    go back to the deload."

### The page of the mesocycle
- Shows each microcycle and the deload in the order they come, so a microcycle
  added in the deload is below "Deload". Those that have begun show how many
  workouts are done and skipped: "1 of 4 workouts" in the current one as on
  Train, and "3 workouts done · 1 skipped", "1 workout done" or "4 workouts
  skipped" in one that is over. Tapping them does nothing.
- The deload shows the same as a microcycle.
- It opens with the current microcycle in view.
- "Add microcycle" doesn't ask. Once the page is longer than the screen, it
  scrolls so that the row stays where it was. At 52 microcycles the row isn't
  there, also not on Train.
- "End mesocycle" asks first, except when the mesocycle is complete.
  Then Train shows from the top.

### The deload and the end
- The deload looks and works like a microcycle, also while a workout is open.
  Only the texts differ: "Deload · Go easy" and "This deload".
- When the mesocycle is complete it says "You finished 6 microcycles and the
  deload.", or without a deload "You finished 8 microcycles." One is "1
  microcycle". It says "finished" also if workouts were skipped.
- When the mesocycle is complete, "Add microcycle" is on Train too, and Train
  then shows the new microcycle. If one is added in the deload, Train stays in
  the deload.

### Changing a workout
- If only the RIR is missing, Done logs nothing, makes the set current and shows
  "Pick a RIR." below it. It doesn't open the choices. The message goes when a
  RIR is picked, or the set is logged or deleted.
- If the reps or a valid weight are missing too, Done only goes to those, as in
  Log a workout. "Pick a RIR." doesn't show then, because the user would be sent
  to another field than the one it is about.
- The circle of the current set is grey as long as the RIR is missing.
- The RIR choices have no "None".
- Deleting an exercise asks "Delete it next time too?", after the question about
  its logged sets if it has any. Back cancels deleting in both. The second has no
  button for that, because Undo is there right after.
- The line with Undo says "For the rest of the mesocycle" if that was chosen.
- "Delete it next time too?" isn't asked in the deload, nor if the
  mesocycle has ended or couldn't be read.

### Back on Android
- Goes where "‹ Train" or "‹ Plan" goes, and closes a question without doing
  anything. It doesn't fold anything.

### When storing or loading fails
- "Couldn’t start this mesocycle. Try again." shows below "Start mesocycle",
  and "Couldn’t save. Try again." directly below what was tapped: Skip,
  "Add microcycle", "End mesocycle" or "Finish mesocycle". A question closes
  first. The message goes when something is stored or the page is left.
- Below the name of the mesocycle, or "No active mesocycle", come in this order,
  until the app closes or as said above: "Couldn’t load your active
  mesocycle.", "Couldn’t load your saved mesocycles.", which only shows without
  an active one, and "Couldn’t load your logged workouts.". "Finished <name>"
  comes after them.

### Large text and screen readers
- Everything wraps and nothing is cut off. "Skip" goes below "Next workout" if
  there is no room next to it.
- The bar isn't read. "This microcycle" is, with "1 of 4 workouts done, 1
  skipped" and whether it is unfolded.
- "Skip" is read as "Skip <name>", and "Start workout" and "Continue" with the
  name of the workout too.
- After Skip, the focus goes to the name of the next workout, which is read as
  "Skipped <name>. Next workout: <next name>". If the microcycle was completed,
  it goes to the name of the mesocycle, and what is below it is read too.

## Decisions
- Every logged set of a mesocycle needs a RIR, unlike in other workouts,
  because Progression needs to know the effort of every set. The weight is
  optional, because it doesn't apply to every exercise.
- The microcycle of a started mesocycle can't be changed, except by deleting
  an exercise during a workout. For other workouts, the user starts a new
  mesocycle.
- Only the next workout can be skipped, because skipping a later one ahead
  of time has no use: a later one can be started without skipping anything.
- A microcycle doesn't go on by itself while a workout is still to do: the
  app can't know whether it was left out on purpose or only moved.
- Skipping can't be undone, because it isn't needed: after a wrong tap, the
  skipped workout can simply be started.
- The deload has the same workouts and targets as a microcycle, because the
  user knows how that works. It only has to be easy, and the user chooses
  how. Reconsider with #29, which can plan a lighter microcycle.
- No second deload follows microcycles added during or after the deload,
  because it would often come right after a single microcycle.
- An exercise that was left out completely comes back, although left out sets
  don't: exercises can't be added during a workout, so it would be gone for
  the rest of the mesocycle.
- The entered targets are only for the first microcycle. After that, what
  was logged last time is the target, so the user can judge from it what to
  do now. Reconsider with #29, which plans the targets of each microcycle.
- Ending or starting another mesocycle never deletes anything logged, so
  Progression and Statistics can use it.
- The current microcycle is folded, because a list of all its workouts took too
  much space and was confusing. The bar shows the same at a glance.
- Tapping another workout unfolds it instead of starting it, so the user sees
  what they are about to do and can't start it by accident.
- Skipping only asks for the last workout to do. Any other skipped workout can
  still be started, but then the microcycle is over.
- Adding a microcycle and ending are on the page of the mesocycle, not with the
  microcycle, because they change the mesocycle. They are on Train only when
  the mesocycle is complete and one of them is the next step.
- "End mesocycle" is black, not red like deleting, because nothing logged is
  lost: the user only finishes early.
- Deleting an exercise asks two questions in a row instead of one with three
  answers, which was too much at once.
