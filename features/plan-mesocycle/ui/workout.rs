//! A workout of the mesocycle being built.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{
    draft::{not_kept, use_keep_soon, use_keeping_at_the_end},
    reorder::{Heading, MoveButtons},
};
use crate::{
    create_exercises::core::Exercises,
    create_workouts::{ExercisePickerPage, SetEditorPage},
    plan_mesocycle::core::{Draft, Planner, Problem, count, exercise_name, set_count},
    shared::{
        data_model::WorkoutExercise,
        list::{Direction, Reordering, Row},
        ui::{FullScreenPage, MenuItem, QuestionDialog, RemovedRow, RowMenu, TextField},
    },
};

/// The key of the row with the button to add exercises.
const ADD: &str = "add";

/// What covers the workout.
#[derive(Clone, PartialEq)]
enum Page {
    AddExercises,
    EditSets(WorkoutExercise),
    /// Asks before deleting an exercise.
    Delete(WorkoutExercise),
}

#[component]
pub fn WorkoutPage(id: Uuid, on_close: EventHandler) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut page = use_signal(|| None);
    let close = move |_| page.set(None);
    let reordering = use_signal(Reordering::default);
    let keep_soon = use_keep_soon(planner);
    use_keeping_at_the_end(planner);

    let state = planner.read();
    let draft = state.draft();
    let exercises = exercises.read();
    let (Some(workout), Some(number)) = (draft.workout(id), draft.workout_number(id)) else {
        return rsx! {};
    };
    let title = format!("Workout {number}");
    let set_total = workout.exercises.iter().map(set_count).sum();
    let can_add = !exercises.is_empty();
    let rows = draft.exercise_rows(id);

    rsx! {
        FullScreenPage {
            class: "building",
            title: title.clone(),
            back_to: "New mesocycle",
            on_close,
            is_covered: page.read().is_some(),
            footer: not_kept(&state),
            div { class: "card card-rows",
                div { class: "field-row",
                    label { r#for: "workout-name", "Name" }
                    TextField {
                        id: "workout-name",
                        class: "field",
                        placeholder: title,
                        autocapitalize: "sentences",
                        text: workout.name.clone(),
                        on_text: move |name| {
                            planner.write().type_in(|draft| draft.set_workout_name(id, name));
                            keep_soon.call(());
                        },
                    }
                }
            }
            Heading { text: "Exercises", can_reorder: workout.exercises.len() > 1, reordering,
                if !workout.exercises.is_empty() {
                    p { class: "detail",
                        {count(workout.exercises.len(), "exercise")}
                        " · "
                        {count(set_total, "set")}
                    }
                }
            }
            if can_add || !rows.is_empty() {
                ul { class: "card card-rows", role: "list",
                    for Row { item: exercise, removed } in rows {
                        if reordering.read().is_on() {
                            if !removed {
                                li {
                                    key: "{exercise.id}",
                                    class: "menu-row",
                                    class: if reordering.read().last_moved() == Some(exercise.id) { "tinted" },
                                    div { class: "row",
                                        ExerciseText { exercise: exercise.clone() }
                                    }
                                    MoveButtons {
                                        id: exercise.id,
                                        name: exercise_name(&exercises, exercise.exercise_id),
                                        can_move_up: draft.can_move_exercise(id, exercise.id, Direction::Up),
                                        can_move_down: draft.can_move_exercise(id, exercise.id, Direction::Down),
                                        reordering,
                                        on_move: {
                                            let exercise = exercise.id;
                                            move |direction| {
                                                planner.write().change(|d| d.move_exercise(id, exercise, direction))
                                            }
                                        },
                                    }
                                }
                            }
                        } else if removed {
                            li { key: "{exercise.id}",
                                RemovedRow {
                                    name: exercise_name(&exercises, exercise.exercise_id),
                                    on_undo: move |_| planner.write().change(Draft::undo_remove),
                                }
                            }
                        } else {
                            li { key: "{exercise.id}", class: "menu-row",
                                button {
                                    r#type: "button",
                                    class: "row",
                                    onclick: {
                                        let exercise = exercise.clone();
                                        move |_| page.set(Some(Page::EditSets(exercise.clone())))
                                    },
                                    ExerciseText { exercise: exercise.clone() }
                                }
                                RowMenu { name: exercise_name(&exercises, exercise.exercise_id),
                                    MenuItem {
                                        text: "Delete",
                                        is_destructive: true,
                                        onclick: {
                                            let exercise = exercise.clone();
                                            move |_| {
                                                if exercise.sets.is_empty() {
                                                    planner.write().change(|d| d.remove_exercise(id, exercise.id));
                                                } else {
                                                    page.set(Some(Page::Delete(exercise.clone())));
                                                }
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                    if can_add && !reordering.read().is_on() {
                        li { key: "{ADD}",
                            button {
                                r#type: "button",
                                class: "add-row",
                                onclick: move |_| page.set(Some(Page::AddExercises)),
                                svg { view_box: "0 0 12 12", "aria-hidden": "true",
                                    path { d: "M1 6h10M6 1v10" }
                                }
                                "Add exercises"
                            }
                        }
                    }
                }
            }
            if !can_add && !reordering.read().is_on() {
                p { class: "detail", "You need at least one exercise first." }
                button {
                    r#type: "button",
                    class: "button outlined first-exercise",
                    onclick: move |_| page.set(Some(Page::AddExercises)),
                    "New exercise"
                }
            }
        }
        match page() {
            Some(Page::AddExercises) => rsx! {
                ExercisePickerPage {
                    in_workout: workout.exercises.iter().map(|e| e.exercise_id).collect::<Vec<_>>(),
                    on_add: move |exercises| planner.write().change(|d| d.add_exercises(id, exercises)),
                    on_close: close,
                }
            },
            Some(Page::EditSets(exercise)) => rsx! {
                SetEditorPage {
                    name: exercise_name(&exercises, exercise.exercise_id),
                    details: exercises.get(exercise.exercise_id).map(|e| e.details()),
                    sets: exercise.sets,
                    rir_required: true,
                    on_done: move |sets| planner.write().change(|d| d.set_sets(id, exercise.id, sets)),
                    on_close: close,
                }
            },
            Some(Page::Delete(exercise)) => rsx! {
                QuestionDialog {
                    title: "Delete {exercise_name(&exercises, exercise.exercise_id)}?",
                    detail: "Its {count(set_count(&exercise), \"set\")} will be deleted too.",
                    cancel: "Keep exercise",
                    confirm: "Delete exercise",
                    is_destructive: true,
                    on_cancel: close,
                    on_confirm: move |_| {
                        planner.write().change(|d| d.remove_exercise(id, exercise.id));
                        page.set(None);
                    },
                }
            },
            None => rsx! {},
        }
    }
}

#[component]
fn ExerciseText(exercise: WorkoutExercise) -> Element {
    let planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let is_marked = planner
        .read()
        .draft()
        .is_marked(Problem::NoSets(exercise.id));

    rsx! {
        span { class: "text",
            span { class: "name", {exercise_name(&exercises.read(), exercise.exercise_id)} }
            if exercise.sets.is_empty() {
                span { class: if is_marked { "missing" } else { "detail" }, "No sets yet" }
            }
            super::Sets { sets: exercise.sets }
        }
    }
}
