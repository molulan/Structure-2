//! What the exercises of a workout are called, on screen and by
//! screen readers.

use super::ExerciseView;
use crate::create_workouts::core::{describe, describe_aloud};

pub fn exercise_name(name: Option<&str>) -> String {
    name.unwrap_or("Unknown exercise").into()
}

/// A line below the name of a folded exercise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryLine {
    pub shown: String,
    /// For screen readers, if they read something else.
    pub aloud: Option<String>,
}

impl ExerciseView {
    /// How many sets are done, for an open exercise.
    pub fn count(&self) -> String {
        match self.total {
            0 => "No sets".into(),
            total => format!("{} of {total}", self.logged),
        }
    }

    /// The plan, or how many sets are done, for a folded exercise.
    pub fn summary(&self) -> Vec<SummaryLine> {
        if let Some(plan) = &self.untouched_plan {
            let lines = plan.iter().map(|group| SummaryLine {
                shown: describe(group),
                aloud: Some(describe_aloud(group)),
            });
            return lines.collect();
        }
        let shown = match (self.logged, self.total) {
            (_, 0) => "No sets".into(),
            (logged, total) => format!("{logged} of {total} sets done"),
        };
        vec![SummaryLine { shown, aloud: None }]
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn exercises_tell_how_many_sets_are_done() {
        let cases = [
            (0, 0, "No sets", "No sets"),
            (0, 1, "0 of 1", "0 of 1 sets done"),
            (1, 3, "1 of 3", "1 of 3 sets done"),
        ];
        for (logged, total, count, summary) in cases {
            let exercise = ExerciseView {
                id: Uuid::new_v4(),
                name: None,
                is_open: false,
                logged,
                total,
                untouched_plan: None,
            };
            assert_eq!(exercise.count(), count);
            let line = SummaryLine {
                shown: summary.into(),
                aloud: None,
            };
            assert_eq!(exercise.summary(), [line]);
        }
    }
}
