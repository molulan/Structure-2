//! How a started mesocycle and the questions about it read, on screen and by
//! screen readers.

use super::{
    MesocycleLog, Question,
    progress::{Counts, Progress},
};
use crate::{
    log_workout::core::WorkoutLog,
    plan_mesocycle::core::count,
    shared::data_model::{Period, SkippedWorkout, StartedMesocycle},
};

/// At the start of a line.
pub fn period_name(period: Period) -> String {
    match period {
        Period::Microcycle(number) => format!("Microcycle {number}"),
        Period::Deload => "Deload".into(),
    }
}

/// At the start of a sentence.
pub fn the_period(period: Period) -> String {
    match period {
        Period::Microcycle(_) => period_name(period),
        Period::Deload => "The deload".into(),
    }
}

/// Within a sentence.
fn the_period_within(period: Period) -> String {
    match period {
        Period::Microcycle(number) => format!("microcycle {number}"),
        Period::Deload => "the deload".into(),
    }
}

/// Below the name of a mesocycle that isn't complete.
pub fn where_it_is(period: Period, microcycles: u8) -> String {
    match period {
        Period::Microcycle(number) => format!("Microcycle {number} of {microcycles}"),
        Period::Deload => "Deload · Go easy".into(),
    }
}

/// What was finished when it is complete.
pub fn what_was_finished(mesocycle: &StartedMesocycle) -> String {
    let microcycles = count(mesocycle.microcycles.into(), "microcycle");
    let deload = if mesocycle.deload {
        " and the deload"
    } else {
        ""
    };
    format!("You finished {microcycles}{deload}.")
}

impl Counts {
    /// In the current microcycle or deload.
    pub fn shown(self) -> String {
        match self.skipped {
            0 => format!("{} of {}", self.done, count(self.total, "workout")),
            skipped => format!("{} done · {skipped} skipped", self.done),
        }
    }

    /// The same for screen readers.
    pub fn aloud(self) -> String {
        let done = format!("{} of {} done", self.done, count(self.total, "workout"));
        match self.skipped {
            0 => done,
            skipped => format!("{done}, {skipped} skipped"),
        }
    }

    /// In a microcycle or deload that is over.
    pub fn at_the_end(self) -> String {
        match (self.done, self.skipped) {
            (0, skipped) => format!("{} skipped", count(skipped, "workout")),
            (done, 0) => format!("{} done", count(done, "workout")),
            (done, skipped) => format!("{} done · {skipped} skipped", count(done, "workout")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionText {
    pub title: String,
    pub detail: String,
    /// The button that changes nothing.
    pub cancel: String,
    pub confirm: String,
}

impl MesocycleLog {
    pub fn question_text(&self, log: &WorkoutLog) -> Option<QuestionText> {
        let question = self.question()?;
        let progress = self.progress(log)?;
        let period = progress.current()?;
        Some(match question {
            Question::Start(new) if new.mesocycle_id == progress.mesocycle.mesocycle_id => {
                restart_text(&new.name, period)
            }
            Question::Start(new) => start_text(&new.name, progress.mesocycle, period),
            Question::Skip => skip_text(progress, period)?,
            Question::End => QuestionText {
                title: format!("End {}?", progress.mesocycle.name),
                detail: "It can’t be continued after this. What you logged is kept.".into(),
                cancel: "Continue mesocycle".into(),
                confirm: "End mesocycle".into(),
            },
        })
    }
}

fn start_text(new: &str, active: &StartedMesocycle, period: Period) -> QuestionText {
    let place = match period {
        Period::Microcycle(number) => format!("at microcycle {number} of {}", active.microcycles),
        Period::Deload => "in the deload".into(),
    };
    QuestionText {
        title: format!("End {}?", active.name),
        detail: format!(
            "It’s {place} and can’t be continued once you start {new}. What you logged is kept."
        ),
        cancel: format!("Continue {}", active.name),
        confirm: format!("Start {new}"),
    }
}

fn restart_text(name: &str, period: Period) -> QuestionText {
    let place = the_period_within(period);
    let (detail, cancel) = match period {
        Period::Microcycle(1) => (
            "You start again with the first microcycle. What you logged is kept.".into(),
            "Don’t restart".into(),
        ),
        _ => (
            format!(
                "You go back to microcycle 1 with the targets you planned, and can’t return to \
                 {place}. What you logged is kept."
            ),
            format!("Stay in {place}"),
        ),
    };
    QuestionText {
        title: format!("Restart {name}?"),
        detail,
        cancel,
        confirm: "Restart".into(),
    }
}

/// `None` if there is nothing to skip.
fn skip_text(progress: Progress, period: Period) -> Option<QuestionText> {
    let next = progress.next()?;
    let mut mesocycle = progress.mesocycle.clone();
    mesocycle.skipped.push(SkippedWorkout {
        period,
        workout_id: next.id,
    });
    let after = Progress {
        mesocycle: &mesocycle,
        ..progress
    };
    let what_happens = match after.current() {
        Some(period) => format!("{} begins", the_period(period)),
        None => "The mesocycle is then complete".into(),
    };
    Some(QuestionText {
        title: format!("Skip {}?", next.name),
        detail: format!(
            "{what_happens}, and you can’t go back to {}.",
            the_period_within(period)
        ),
        cancel: "Don’t skip".into(),
        confirm: "Skip workout".into(),
    })
}
