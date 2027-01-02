//! State and rules for planning mesocycles. Must not depend on a UI framework.

mod draft;
mod text;

use std::io;

use uuid::Uuid;

pub use self::{
    draft::{DayRow, Draft, MAX_MICROCYCLES, Problem, Unfinished, WRONG_MICROCYCLES},
    text::{count, day_names, exercise_name, length, set_count, workout_count},
};
use crate::{
    create_exercises::core::Exercises,
    shared::{
        data_model::Mesocycle,
        list::{Removed, Row, rows},
    },
};

/// Where mesocycles are kept between app starts. After an error, loading must
/// not have destroyed what could not be read, and saving must have kept what
/// was saved before.
pub trait MesocycleStorage {
    /// Returns an empty list if nothing was saved yet.
    fn load_library(&self) -> io::Result<Vec<Mesocycle>>;

    /// Replaces the whole library.
    fn save_library(&self, mesocycles: &[Mesocycle]) -> io::Result<()>;

    fn load_unfinished(&self) -> io::Result<Option<Unfinished>>;

    /// Replaces the unfinished mesocycle. `None` if there is none anymore.
    fn save_unfinished(&self, unfinished: Option<&Unfinished>) -> io::Result<()>;
}

/// What could not be stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Save,
    Discard,
    Delete,
    Undo,
}

/// The saved mesocycles and the one being built.
pub struct Planner {
    /// Oldest first. Always matches what is in storage.
    library: Vec<Mesocycle>,
    removed: Option<Removed<Mesocycle>>,
    library_load_failed: bool,
    draft: Draft,
    unfinished_load_failed: bool,
    /// Whether the draft in storage is the current one.
    is_kept: bool,
    keep_failed: bool,
    /// The name of the mesocycle that was just saved.
    saved: Option<String>,
    failure: Option<Failure>,
    storage: Box<dyn MesocycleStorage>,
}

impl Planner {
    /// Starts without what cannot be read.
    pub fn load(storage: impl MesocycleStorage + 'static) -> Self {
        let library = storage.load_library();
        if let Err(error) = &library {
            tracing::error!("Could not load mesocycles: {error}");
        }
        let unfinished = storage.load_unfinished();
        if let Err(error) = &unfinished {
            tracing::error!("Could not load the unfinished mesocycle: {error}");
        }
        let mut planner = Self {
            library_load_failed: library.is_err(),
            library: library.unwrap_or_default(),
            removed: None,
            unfinished_load_failed: unfinished.is_err(),
            draft: Draft::new(unfinished.ok().flatten()),
            is_kept: true,
            keep_failed: false,
            saved: None,
            failure: None,
            storage: Box::new(storage),
        };
        // The app closed after saving it, before this was stored.
        if planner.get(planner.draft.id()).is_some() {
            planner.empty_draft();
        }
        planner
    }

    /// Whether mesocycles saved earlier are missing because they could not be
    /// read.
    pub fn library_load_failed(&self) -> bool {
        self.library_load_failed
    }

    /// The same for the unfinished one.
    pub fn unfinished_load_failed(&self) -> bool {
        self.unfinished_load_failed
    }

    /// The saved mesocycles, newest first, with the one deleted last while that
    /// can be undone.
    pub fn rows(&self) -> Vec<Row<'_, Mesocycle>> {
        let mut rows = rows(&self.library, self.removed.as_ref());
        rows.reverse();
        rows
    }

    /// The saved mesocycles.
    pub fn newest_first(&self) -> impl Iterator<Item = &Mesocycle> {
        self.library.iter().rev()
    }

    /// A saved mesocycle.
    pub fn get(&self, id: Uuid) -> Option<&Mesocycle> {
        self.library.iter().find(|mesocycle| mesocycle.id == id)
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
        let load_failed = self.library_load_failed || self.unfinished_load_failed;
        self.rows().is_empty() && self.draft.unfinished().is_none() && !load_failed
    }

    /// Call when the user begins or continues a mesocycle, or opens a saved one.
    pub fn open(&mut self) {
        self.saved = None;
        self.failure = None;
        if self.draft.unfinished().is_none() {
            self.draft.unmark();
        }
        // Going back closes the page before the field tells that it was left.
        self.draft.leave_microcycles();
    }

    /// The name of the mesocycle that was just saved, until `open` or a
    /// deletion.
    pub fn saved(&self) -> Option<&str> {
        self.saved.as_deref()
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

    /// Moves the draft to the library and returns whether that worked. If
    /// something is missing, marks that instead.
    pub fn save(&mut self, exercises: &Exercises) -> bool {
        self.failure = None;
        let Some(mesocycle) = self.draft.finish(exercises) else {
            return false;
        };
        let name = mesocycle.name.clone();
        self.library.push(mesocycle);
        if !self.store_library(Failure::Save) {
            self.library.pop();
            return false;
        }
        self.removed = None;
        self.saved = Some(name);
        self.empty_draft();
        true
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

    /// Deletes a saved mesocycle and returns whether that worked.
    pub fn delete(&mut self, id: Uuid) -> bool {
        self.failure = None;
        // After saving, it may still be stored as unfinished too. It would be
        // back at the next start if it was only gone from the library.
        self.keep();
        if !self.is_kept {
            self.failure = Some(Failure::Delete);
            return false;
        }
        let Some(index) = self.library.iter().position(|m| m.id == id) else {
            return false;
        };
        let removed = Removed::take_from(&mut self.library, index);
        if !self.store_library(Failure::Delete) {
            removed.put_back(&mut self.library);
            return false;
        }
        self.removed = Some(removed);
        self.saved = None;
        true
    }

    /// Puts back the mesocycle that was deleted last.
    pub fn undo_delete(&mut self) {
        self.failure = None;
        let Some(removed) = self.removed.clone() else {
            return;
        };
        let index = removed.index;
        removed.put_back(&mut self.library);
        if self.store_library(Failure::Undo) {
            self.removed = None;
        } else {
            self.library.remove(index);
        }
    }

    fn store_library(&mut self, failure: Failure) -> bool {
        let result = self.storage.save_library(&self.library);
        if let Err(error) = &result {
            tracing::error!("Could not store mesocycles: {error}");
            self.failure = Some(failure);
        }
        result.is_ok()
    }

    fn empty_draft(&mut self) {
        self.draft = Draft::new(None);
        self.is_kept = false;
        self.keep();
    }
}

#[cfg(test)]
mod tests;
