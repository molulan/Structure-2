//! A mesocycle as filled in, so also when it is not complete yet.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::text::day_name;
use crate::shared::{
    data_model::{Day, Workout},
    weight::is_digits,
};

const MAX_MICROCYCLES: u8 = 52;
const MAX_DAYS: usize = 31;

pub const WRONG_MICROCYCLES: &str = "Enter 1 to 52 microcycles.";

/// What is stored of a draft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unfinished {
    /// The mesocycle has the same id once it is saved.
    id: Uuid,
    name: String,
    /// As typed.
    microcycles: String,
    deload: bool,
    pub days: Vec<Day>,
}

impl Unfinished {
    fn is_empty(&self) -> bool {
        self.name.is_empty() && self.microcycles.is_empty() && self.deload && self.days.is_empty()
    }
}

/// Something that is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    WrongMicrocycles,
}

/// A day to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayRow {
    pub day: Day,
    pub name: String,
}

/// The state of the pages to build a mesocycle.
#[derive(Debug)]
pub struct Draft {
    filled_in: Unfinished,
    /// Problems to show, until they are solved.
    marked: Vec<Problem>,
}

impl Draft {
    /// Starts empty without an unfinished mesocycle.
    pub fn new(unfinished: Option<Unfinished>) -> Self {
        let mut draft = Self {
            filled_in: unfinished.unwrap_or_else(|| Unfinished {
                id: Uuid::new_v4(),
                name: String::new(),
                microcycles: String::new(),
                deload: true,
                days: Vec::new(),
            }),
            marked: Vec::new(),
        };
        // The user left the field before the app closed.
        draft.leave_microcycles();
        draft
    }

    /// `None` while nothing is filled in or changed.
    pub fn unfinished(&self) -> Option<&Unfinished> {
        Some(&self.filled_in).filter(|filled_in| !filled_in.is_empty())
    }

    pub fn name(&self) -> &str {
        &self.filled_in.name
    }

    pub fn set_name(&mut self, name: String) {
        self.filled_in.name = name;
        self.changed();
    }

    /// The number of microcycles, as typed.
    pub fn microcycles(&self) -> &str {
        &self.filled_in.microcycles
    }

    /// Keeps the old text if `text` does not fit in the field.
    pub fn set_microcycles(&mut self, text: &str) {
        if is_digits(text, 2) {
            self.filled_in.microcycles = text.into();
            self.changed();
        }
    }

    /// Call when the user leaves the field, to mark a wrong number.
    pub fn leave_microcycles(&mut self) {
        if self.microcycles_problem() == Some(Problem::WrongMicrocycles) {
            self.mark(Problem::WrongMicrocycles);
        }
    }

    pub fn deload(&self) -> bool {
        self.filled_in.deload
    }

    pub fn set_deload(&mut self, deload: bool) {
        if deload != self.filled_in.deload {
            self.filled_in.deload = deload;
            self.changed();
        }
    }

    pub fn days(&self) -> &[Day] {
        &self.filled_in.days
    }

    /// The days to show.
    pub fn day_rows(&self) -> Vec<DayRow> {
        let mut number = 1;
        let to_row = |day: &Day| {
            let name = day_name(day, number);
            if day.workout().is_some() {
                number += 1;
            }
            DayRow {
                day: day.clone(),
                name,
            }
        };
        self.filled_in.days.iter().map(to_row).collect()
    }

    pub fn can_add_day(&self) -> bool {
        self.filled_in.days.len() < MAX_DAYS
    }

    /// Adds a workout without exercises to the end.
    pub fn add_workout(&mut self) {
        self.add_day(Day::Workout(Workout {
            id: Uuid::new_v4(),
            name: String::new(),
            exercises: Vec::new(),
        }));
    }

    pub fn add_rest_day(&mut self) {
        self.add_day(Day::Rest(Uuid::new_v4()));
    }

    fn add_day(&mut self, day: Day) {
        if self.can_add_day() {
            self.filled_in.days.push(day);
            self.changed();
        }
    }

    /// Whether to show the problem. That starts when the user leaves the field.
    pub fn is_marked(&self, problem: Problem) -> bool {
        self.marked.contains(&problem)
    }

    #[cfg(test)]
    pub fn marked(&self) -> &[Problem] {
        &self.marked
    }

    fn microcycles_problem(&self) -> Option<Problem> {
        match self.filled_in.microcycles.parse() {
            Ok(1..=MAX_MICROCYCLES) => None,
            Ok(_) => Some(Problem::WrongMicrocycles),
            Err(_) => None,
        }
    }

    fn mark(&mut self, problem: Problem) {
        if !self.is_marked(problem) {
            self.marked.push(problem);
        }
    }

    /// Call after every change. Forgets the problems that it solved.
    fn changed(&mut self) {
        let problem = self.microcycles_problem();
        self.marked.retain(|&marked| Some(marked) == problem);
    }
}
