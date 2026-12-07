//! Shared helpers for all days.

use std::fs;
use std::path::PathBuf;

/// Reads the puzzle input for `day` from `inputs/dayXX.txt`.
///
/// Panics with an explanation if the file is missing.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "Cannot read input {} ({err}). Fetch it with `scripts/new-day.sh {day}` \
             or save it there from https://adventofcode.com/2026/day/{day}/input.",
            path.display()
        )
    })
}
