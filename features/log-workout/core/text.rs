//! What the values, exercises and questions of a workout are called, on screen
//! and by screen readers.

use super::{ExerciseView, Question, RirChoices, SetView, WorkoutView};
use crate::{
    create_workouts::core::{describe, describe_aloud},
    shared::data_model::RepTarget,
};

/// Shows for a value that is not there.
pub const EMPTY: &str = "–";

pub fn exercise_name(name: Option<&str>) -> String {
    name.unwrap_or("Unknown exercise").into()
}

/// Reps or a weight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberText {
    /// Shows while nothing is typed.
    pub placeholder: String,
    /// Empty if there is no number.
    pub unit: &'static str,
    /// The name with the value, for screen readers.
    pub aloud: String,
    /// The name of the field, for screen readers. They read what is typed
    /// themselves.
    pub field_aloud: String,
}

impl SetView {
    pub fn reps_text(&self) -> NumberText {
        let (target, target_aloud) = match self.target {
            Some(RepTarget::Exact(reps)) => (reps.to_string(), format!("target {reps}")),
            Some(RepTarget::Range { lowest, highest }) => (
                format!("{lowest}–{highest}"),
                format!("target {lowest} to {highest}"),
            ),
            Some(RepTarget::Amrap) => ("AMRAP".into(), "as many reps as possible".into()),
            None => (EMPTY.into(), "none".into()),
        };
        let is_empty = self.reps.is_empty();
        let has_number = !is_empty || !matches!(self.target, None | Some(RepTarget::Amrap));
        let unit = match if is_empty { &target } else { &self.reps }.as_str() {
            _ if !has_number => "",
            "1" => "rep",
            _ => "reps",
        };
        let value = if is_empty { &target_aloud } else { &self.reps };
        NumberText {
            unit,
            aloud: format!("Reps, {value}"),
            field_aloud: match self.target {
                Some(_) if is_empty => format!("Reps, {target_aloud}"),
                _ => "Reps".into(),
            },
            placeholder: target,
        }
    }

    pub fn weight_text(&self) -> NumberText {
        let is_empty = self.weight.is_empty();
        let value = if is_empty { "none" } else { &self.weight };
        NumberText {
            placeholder: EMPTY.into(),
            unit: if is_empty { "" } else { "kg" },
            aloud: format!("Weight in kg, {value}"),
            field_aloud: "Weight in kg".into(),
        }
    }

    pub fn rir_aloud(&self) -> String {
        match self.rir {
            Some(rir) => format!("Reps in reserve, {rir}"),
            None => "Reps in reserve, none".into(),
        }
    }
}

impl RirChoices {
    /// On the button that shows these choices.
    pub fn label(self) -> &'static str {
        match self {
            Self::From0To5 => "5–0",
            Self::From6To10 => "6+",
        }
    }

    pub fn aloud(self) -> &'static str {
        match self {
            Self::From0To5 => "5 to 0",
            Self::From6To10 => "6 to 10",
        }
    }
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
            (1, 1) => "1 set done".into(),
            (logged, total) if logged == total => format!("{total} sets done"),
            (logged, total) => format!("{logged} of {total} sets done"),
        };
        vec![SummaryLine { shown, aloud: None }]
    }
}

impl WorkoutView {
    /// How many sets are done.
    pub fn progress(&self) -> String {
        match (self.logged, self.total) {
            (_, 0) => "No sets".into(),
            (logged, 1) => format!("{logged} of 1 set done"),
            (logged, total) => format!("{logged} of {total} sets done"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionText {
    pub title: String,
    pub detail: String,
    /// The safe answer.
    pub cancel: &'static str,
    pub confirm: &'static str,
}

impl Question {
    pub fn text(&self) -> QuestionText {
        match self {
            Self::Finish { not_logged } => QuestionText {
                title: "Finish workout?".into(),
                detail: match not_logged {
                    1 => "1 set isn’t logged and will be left out.".into(),
                    _ => format!("{not_logged} sets aren’t logged and will be left out."),
                },
                cancel: "Back to workout",
                confirm: "Finish workout",
            },
            Self::Discard { logged } => QuestionText {
                title: "Discard this workout?".into(),
                detail: format!("{} will be lost.", logged_sets(*logged)),
                cancel: "Keep workout",
                confirm: "Discard workout",
            },
            Self::DeleteExercise { name, logged, .. } => QuestionText {
                title: format!("Delete {}?", exercise_name(name.as_deref())),
                detail: format!("{} will be deleted too.", logged_sets(*logged)),
                cancel: "Keep exercise",
                confirm: "Delete exercise",
            },
            Self::DeleteNextTime { name, .. } => QuestionText {
                title: "Delete it next time too?".into(),
                detail: format!(
                    "{} is in this workout in every microcycle.",
                    exercise_name(name.as_deref())
                ),
                cancel: "Only this time",
                confirm: "For the rest of the mesocycle",
            },
        }
    }
}

fn logged_sets(count: usize) -> String {
    match count {
        1 => "The set you logged".into(),
        _ => format!("The {count} sets you logged"),
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::shared::data_model::SetGroup;

    const RANGE: RepTarget = RepTarget::Range {
        lowest: 8,
        highest: 12,
    };

    fn set(target: Option<RepTarget>, reps: &str, weight: &str, rir: Option<u8>) -> SetView {
        SetView {
            id: Uuid::new_v4(),
            number: 1,
            is_current: false,
            is_logged: false,
            can_log: false,
            target,
            reps: reps.into(),
            weight: weight.into(),
            rir,
            weight_is_filled_in: false,
            rir_is_filled_in: false,
            shows_weight_error: false,
            needs_rir: false,
            shows_rir_error: false,
        }
    }

    #[test]
    fn reps_show_the_target_until_they_are_typed() {
        let exact = |reps| Some(RepTarget::Exact(reps));
        let amrap = Some(RepTarget::Amrap);
        let many = "Reps, as many reps as possible";
        // Target, typed, placeholder, unit, aloud, name of the field.
        let cases = [
            (
                exact(10),
                "",
                "10",
                "reps",
                "Reps, target 10",
                "Reps, target 10",
            ),
            (exact(1), "", "1", "rep", "Reps, target 1", "Reps, target 1"),
            (exact(10), "1", "10", "rep", "Reps, 1", "Reps"),
            (exact(1), "0", "1", "reps", "Reps, 0", "Reps"),
            (
                Some(RANGE),
                "",
                "8–12",
                "reps",
                "Reps, target 8 to 12",
                "Reps, target 8 to 12",
            ),
            (Some(RANGE), "9", "8–12", "reps", "Reps, 9", "Reps"),
            (amrap, "", "AMRAP", "", many, many),
            (amrap, "20", "AMRAP", "reps", "Reps, 20", "Reps"),
            (None, "", "–", "", "Reps, none", "Reps"),
            (None, "8", "–", "reps", "Reps, 8", "Reps"),
        ];
        for (target, typed, placeholder, unit, aloud, field_aloud) in cases {
            let expected = NumberText {
                placeholder: placeholder.into(),
                unit,
                aloud: aloud.into(),
                field_aloud: field_aloud.into(),
            };
            assert_eq!(set(target, typed, "", None).reps_text(), expected);
        }
    }

    #[test]
    fn an_empty_weight_or_rir_has_no_unit_and_is_none() {
        for (weight, unit, aloud) in [
            ("", "", "Weight in kg, none"),
            ("22.5", "kg", "Weight in kg, 22.5"),
            (",", "kg", "Weight in kg, ,"),
        ] {
            let text = set(None, "", weight, None).weight_text();
            assert_eq!((text.unit, text.aloud.as_str()), (unit, aloud));
            assert_eq!(text.placeholder, "–");
            assert_eq!(text.field_aloud, "Weight in kg");
        }
        let rir_aloud = |rir| set(None, "", "", rir).rir_aloud();
        assert_eq!(rir_aloud(None), "Reps in reserve, none");
        assert_eq!(rir_aloud(Some(0)), "Reps in reserve, 0");
    }

    #[test]
    fn exercises_tell_how_many_sets_are_done() {
        let cases = [
            (0, 0, "No sets", "No sets"),
            (0, 1, "0 of 1", "0 of 1 sets done"),
            (1, 1, "1 of 1", "1 set done"),
            (1, 3, "1 of 3", "1 of 3 sets done"),
            (3, 3, "3 of 3", "3 sets done"),
        ];
        for (logged, total, count, summary) in cases {
            let mut exercise = ExerciseView {
                id: Uuid::new_v4(),
                name: None,
                is_open: false,
                logged,
                total,
                untouched_plan: None,
                sets: Vec::new(),
            };
            assert_eq!(exercise.count(), count);
            let line = SummaryLine {
                shown: summary.into(),
                aloud: None,
            };
            assert_eq!(exercise.summary(), [line]);

            let group = |count, reps| SetGroup {
                count,
                reps,
                weight_grams: None,
                rir: None,
            };
            exercise.untouched_plan = Some(vec![group(3, RANGE), group(1, RepTarget::Amrap)]);
            let lines = exercise.summary();
            let shown: Vec<_> = lines.iter().map(|line| line.shown.as_str()).collect();
            assert_eq!(shown, ["3 × 8–12", "1 × AMRAP"]);
            assert_eq!(lines[0].aloud.as_deref(), Some("3 sets of 8 to 12 reps"));
        }
    }

    #[test]
    fn a_workout_tells_how_many_sets_are_done() {
        for (logged, total, progress) in [
            (0, 0, "No sets"),
            (0, 1, "0 of 1 set done"),
            (1, 1, "1 of 1 set done"),
            (0, 3, "0 of 3 sets done"),
            (4, 11, "4 of 11 sets done"),
        ] {
            let workout = WorkoutView {
                name: "Push day".into(),
                exercises: Vec::new(),
                logged,
                total,
                can_finish: false,
                all_logged: false,
            };
            assert_eq!(workout.progress(), progress);
        }
    }

    #[test]
    fn questions_tell_how_many_sets_they_are_about() {
        let delete = |name: Option<&str>, logged| Question::DeleteExercise {
            id: Uuid::new_v4(),
            name: name.map(Into::into),
            logged,
            repeats: false,
        };
        let cases = [
            (
                Question::Finish { not_logged: 1 },
                "Finish workout?",
                "1 set isn’t logged and will be left out.",
                ["Back to workout", "Finish workout"],
            ),
            (
                Question::Finish { not_logged: 3 },
                "Finish workout?",
                "3 sets aren’t logged and will be left out.",
                ["Back to workout", "Finish workout"],
            ),
            (
                Question::Discard { logged: 1 },
                "Discard this workout?",
                "The set you logged will be lost.",
                ["Keep workout", "Discard workout"],
            ),
            (
                Question::Discard { logged: 2 },
                "Discard this workout?",
                "The 2 sets you logged will be lost.",
                ["Keep workout", "Discard workout"],
            ),
            (
                delete(Some("Dip"), 1),
                "Delete Dip?",
                "The set you logged will be deleted too.",
                ["Keep exercise", "Delete exercise"],
            ),
            (
                delete(None, 2),
                "Delete Unknown exercise?",
                "The 2 sets you logged will be deleted too.",
                ["Keep exercise", "Delete exercise"],
            ),
            (
                Question::DeleteNextTime {
                    id: Uuid::new_v4(),
                    name: Some("Dip".into()),
                },
                "Delete it next time too?",
                "Dip is in this workout in every microcycle.",
                ["Only this time", "For the rest of the mesocycle"],
            ),
        ];
        for (question, title, detail, buttons) in cases {
            let text = question.text();
            assert_eq!((text.title.as_str(), text.detail.as_str()), (title, detail));
            assert_eq!([text.cancel, text.confirm], buttons);
        }
    }

    #[test]
    fn rir_choices_are_shown_from_high_to_low_and_switch_to_the_others() {
        let (low, high) = (RirChoices::From0To5, RirChoices::From6To10);
        assert_eq!(low.values(), [5, 4, 3, 2, 1, 0]);
        assert_eq!(high.values(), [10, 9, 8, 7, 6]);
        assert_eq!((low.other(), high.other()), (high, low));
        assert_eq!((low.label(), low.aloud()), ("5–0", "5 to 0"));
        assert_eq!((high.label(), high.aloud()), ("6+", "6 to 10"));
    }
}
