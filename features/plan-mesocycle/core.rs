//! State and rules for planning mesocycles. Must not depend on a UI framework.

mod draft;
mod text;

use std::io;

pub use self::{
    draft::{DayRow, Draft, Problem, Unfinished, WRONG_MICROCYCLES},
    text::{count, exercise_name, set_count, workout_count},
};

/// Where mesocycles are kept between app starts. After an error, loading must
/// not have destroyed what could not be read, and saving must have kept what
/// was saved before.
pub trait MesocycleStorage {
    fn load_unfinished(&self) -> io::Result<Option<Unfinished>>;

    /// Replaces the unfinished mesocycle. `None` if there is none anymore.
    fn save_unfinished(&self, unfinished: Option<&Unfinished>) -> io::Result<()>;
}

/// What could not be stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Discard,
}

/// The mesocycle being built.
pub struct Planner {
    draft: Draft,
    unfinished_load_failed: bool,
    /// Whether the draft in storage is the current one.
    is_kept: bool,
    keep_failed: bool,
    failure: Option<Failure>,
    storage: Box<dyn MesocycleStorage>,
}

impl Planner {
    /// Starts without what cannot be read.
    pub fn load(storage: impl MesocycleStorage + 'static) -> Self {
        let unfinished = storage.load_unfinished();
        if let Err(error) = &unfinished {
            tracing::error!("Could not load the unfinished mesocycle: {error}");
        }
        Self {
            unfinished_load_failed: unfinished.is_err(),
            draft: Draft::new(unfinished.ok().flatten()),
            is_kept: true,
            keep_failed: false,
            failure: None,
            storage: Box::new(storage),
        }
    }

    /// Whether an unfinished mesocycle is missing because it could not be read.
    pub fn unfinished_load_failed(&self) -> bool {
        self.unfinished_load_failed
    }

    /// What is filled in for a new mesocycle.
    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    /// Changes the draft without storing that yet, because storing on every key
    /// is slow. `keep` has to follow soon.
    pub fn type_in(&mut self, change: impl FnOnce(&mut Draft)) {
        let before = self.draft.unfinished().cloned();
        change(&mut self.draft);
        if self.draft.unfinished() != before.as_ref() {
            self.is_kept = false;
            self.failure = None;
        }
    }

    /// Changes the draft and stores it.
    pub fn change(&mut self, change: impl FnOnce(&mut Draft)) {
        self.type_in(change);
        self.keep();
    }

    /// Stores the draft, unless that is already done.
    pub fn keep(&mut self) {
        if self.is_kept {
            return;
        }
        let result = self.storage.save_unfinished(self.draft.unfinished());
        if let Err(error) = &result {
            tracing::error!("Could not store the unfinished mesocycle: {error}");
        }
        self.is_kept = result.is_ok();
        self.keep_failed = result.is_err();
    }

    /// Whether the draft may be lost when the app closes, because it could not
    /// be stored.
    pub fn keep_failed(&self) -> bool {
        self.keep_failed && self.draft.unfinished().is_some()
    }

    /// Whether to say that there are no mesocycles yet.
    pub fn is_empty(&self) -> bool {
        self.draft.unfinished().is_none() && !self.unfinished_load_failed
    }

    /// Call when the user begins or continues a mesocycle.
    pub fn open(&mut self) {
        // Going back closes the page before the field tells that it was left.
        self.draft.leave_microcycles();
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// Call when the user leaves the page where it shows.
    pub fn forget_failure(&mut self) {
        self.failure = None;
    }

    /// Call when the user is asked again whether to do what failed.
    pub fn forget_failure_of(&mut self, failure: Failure) {
        if self.failure == Some(failure) {
            self.failure = None;
        }
    }

    /// Empties the draft and returns whether that worked.
    pub fn discard(&mut self) -> bool {
        self.failure = None;
        // What was cleared may still be stored.
        if self.draft.unfinished().is_some() || !self.is_kept {
            if let Err(error) = self.storage.save_unfinished(None) {
                tracing::error!("Could not discard the unfinished mesocycle: {error}");
                self.failure = Some(Failure::Discard);
                return false;
            }
            self.is_kept = true;
            self.keep_failed = false;
        }
        self.draft = Draft::new(None);
        true
    }
}

#[cfg(test)]
mod tests;
