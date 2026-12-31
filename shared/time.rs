//! Times as they are stored.

use std::time::{SystemTime, UNIX_EPOCH};

/// In whole seconds since 1970, in UTC.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_whole_seconds_since_1970() {
        // Between 2020 and 2100.
        assert!((1_577_836_800..4_102_444_800).contains(&now()));
    }
}
