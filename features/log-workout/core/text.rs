//! What the exercises of a workout are called, on screen and by
//! screen readers.

pub fn exercise_name(name: Option<&str>) -> String {
    name.unwrap_or("Unknown exercise").into()
}
