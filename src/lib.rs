//! Gemeinsame Hilfsfunktionen für alle Tage.

use std::fs;
use std::path::PathBuf;

/// Liest das Puzzle-Input für `day` aus `inputs/dayXX.txt`.
///
/// Bricht mit einer Erklärung ab, wenn die Datei fehlt.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "Input {} nicht lesbar ({err}). Lade es mit `scripts/new-day.sh {day}` \
             oder speichere es von https://adventofcode.com/2026/day/{day}/input dort ab.",
            path.display()
        )
    })
}
