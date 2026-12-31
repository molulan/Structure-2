//! Data types used by more than one feature.
//!
//! These are saved on the phone. Renaming a field or enum variant makes
//! existing data unreadable; changing a label is safe.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Declares an enum with a user-facing label per variant and a list of all variants.
macro_rules! labelled_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn label(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }

            pub fn from_label(label: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.label() == label)
            }
        }
    };
}

labelled_enum!(MuscleGroup {
    Chest => "Chest",
    Back => "Back",
    Shoulders => "Shoulders",
    Biceps => "Biceps",
    Triceps => "Triceps",
    Quads => "Quads",
    Hamstrings => "Hamstrings",
    Glutes => "Glutes",
    Calves => "Calves",
    Core => "Core",
});

labelled_enum!(EquipmentType {
    Barbell => "Barbell",
    Dumbbell => "Dumbbell",
    Kettlebell => "Kettlebell",
    Machine => "Machine",
    Cable => "Cable",
    Bodyweight => "Bodyweight",
    Other => "Other",
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exercise {
    /// Never changes, so other features can refer to the exercise.
    pub id: Uuid,
    pub name: String,
    pub primary_muscle_group: MuscleGroup,
    pub equipment_type: EquipmentType,
}

impl Exercise {
    /// The muscle group and equipment type, such as "Chest · Barbell".
    pub fn details(&self) -> String {
        format!(
            "{} · {}",
            self.primary_muscle_group.label(),
            self.equipment_type.label()
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workout {
    /// Never changes, so other features can refer to the workout.
    pub id: Uuid,
    /// Can be empty in a mesocycle.
    pub name: String,
    pub exercises: Vec<WorkoutExercise>,
}

/// One use of an exercise in a workout. The same exercise can appear more
/// than once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutExercise {
    /// Never changes, and differs from the `id` of the exercise.
    pub id: Uuid,
    /// The `Exercise.id`.
    pub exercise_id: Uuid,
    pub sets: Vec<SetGroup>,
}

/// One or more sets with the same targets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetGroup {
    pub count: u8,
    pub reps: RepTarget,
    /// In grams, because whole numbers store "22.35 kg" exactly.
    pub weight_grams: Option<u32>,
    /// Reps in reserve.
    pub rir: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepTarget {
    Exact(u8),
    Range {
        lowest: u8,
        highest: u8,
    },
    /// As many reps as possible.
    Amrap,
}

/// A training period that repeats one microcycle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mesocycle {
    /// Never changes, so other features can refer to the mesocycle.
    pub id: Uuid,
    pub name: String,
    /// How often the microcycle is done, without the deload.
    pub microcycles: u8,
    /// Whether a deload follows.
    pub deload: bool,
    /// The microcycle, in order. The sets and targets are for the first time.
    pub days: Vec<Day>,
}

/// A day of a microcycle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Day {
    /// Belongs to the mesocycle, and isn't one of the saved workouts.
    Workout(Workout),
    /// Holds an id, to tell rest days apart.
    Rest(Uuid),
}

impl Day {
    pub fn id(&self) -> Uuid {
        match self {
            Day::Workout(workout) => workout.id,
            Day::Rest(id) => *id,
        }
    }

    /// `None` for a rest day.
    pub fn workout(&self) -> Option<&Workout> {
        match self {
            Day::Workout(workout) => Some(workout),
            Day::Rest(_) => None,
        }
    }
}

/// A mesocycle that the user does or did. Times are as in `StartedWorkout`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedMesocycle {
    /// Never changes, and differs each time the same mesocycle is started.
    pub id: Uuid,
    /// The `Mesocycle.id`.
    pub mesocycle_id: Uuid,
    pub name: String,
    pub started_at: u64,
    /// `None` while it is active.
    pub ended_at: Option<u64>,
    /// How many there are without the deload, with those the user added.
    pub microcycles: u8,
    pub deload: bool,
    /// The microcycle after which the deload began. Only stored once more are
    /// added. Until then it is after the last one.
    pub deload_after: Option<u8>,
    /// The microcycle when it was started. Never changes.
    pub days: Vec<StartedDay>,
    pub skipped: Vec<SkippedWorkout>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartedDay {
    Workout(PlannedWorkout),
    /// Holds an id, to tell rest days apart.
    Rest(Uuid),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedWorkout {
    /// The `Workout.id`.
    pub id: Uuid,
    /// Never empty, also if the user didn't name it.
    pub name: String,
    pub exercises: Vec<PlannedExercise>,
}

/// A time that a started mesocycle goes through its workouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Period {
    /// Holds its number, from 1.
    Microcycle(u8),
    Deload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedWorkout {
    pub period: Period,
    /// The `Workout.id`.
    pub workout_id: Uuid,
}

/// Everything the user logged.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedWorkouts {
    pub open: Option<StartedWorkout>,
    /// Oldest first.
    pub finished: Vec<FinishedWorkout>,
}

/// A workout that the user does or did. Times are whole seconds since 1970 in
/// UTC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedWorkout {
    /// Never changes, and differs each time the same workout is started.
    pub id: Uuid,
    /// The `Workout.id`.
    pub workout_id: Uuid,
    pub name: String,
    pub started_at: u64,
    /// What the workout was when it started. Never changes, also not when
    /// sets are deleted.
    pub plan: Vec<PlannedExercise>,
    pub exercises: Vec<StartedExercise>,
    /// The `StartedSet.id`, also when that set is deleted or not logged
    /// anymore.
    pub last_logged: Option<Uuid>,
    /// `None` for a single workout.
    pub mesocycle: Option<MesocycleWorkout>,
}

impl StartedWorkout {
    pub fn planned(&self, exercise: &StartedExercise) -> Option<&PlannedExercise> {
        self.plan.iter().find(|p| p.id == exercise.planned_id)
    }

    pub fn target<'a>(
        &'a self,
        exercise: &StartedExercise,
        set: &'a StartedSet,
    ) -> Option<&'a SetGroup> {
        match set.planned_set {
            Some(planned_set) => self.planned(exercise)?.target(planned_set),
            None => set.added_target.as_ref(),
        }
    }
}

/// What a workout of a started mesocycle belongs to. That is decided when the
/// workout starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MesocycleWorkout {
    /// The `StartedMesocycle.id`.
    pub id: Uuid,
    pub period: Period,
    /// The `PlannedExercise.id` of those the user deleted for the rest of the
    /// mesocycle.
    pub deleted: Vec<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishedWorkout {
    /// Only has sets that are logged, and exercises with such sets.
    #[serde(flatten)]
    pub workout: StartedWorkout,
    pub finished_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedExercise {
    /// The `WorkoutExercise.id`.
    pub id: Uuid,
    /// The `Exercise.id`.
    pub exercise_id: Uuid,
    /// `None` if the exercise could not be found.
    pub name: Option<String>,
    pub sets: Vec<SetGroup>,
}

impl PlannedExercise {
    /// The targets of a `StartedSet.planned_set`.
    pub fn target(&self, planned_set: u16) -> Option<&SetGroup> {
        let mut targets = self
            .sets
            .iter()
            .flat_map(|group| std::iter::repeat_n(group, group.count.into()));
        targets.nth(planned_set.into())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedExercise {
    /// The `PlannedExercise.id`.
    pub planned_id: Uuid,
    pub sets: Vec<StartedSet>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartedSet {
    pub id: Uuid,
    /// Its place among all planned sets of the exercise, counted from 0.
    /// `None` if the user added the set.
    pub planned_set: Option<u16>,
    /// What an added set got from the one above it. `None` for a planned set,
    /// if there was none above it, and if the app didn't store this yet.
    pub added_target: Option<SetGroup>,
    /// `None` while it is not logged.
    pub logged: Option<LoggedSet>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedSet {
    pub reps: u8,
    pub weight_grams: Option<u32>,
    /// Reps in reserve.
    pub rir: Option<u8>,
}
