# Advent of Code 2026 in Rust 🦀🎄

Meine Lösungen für [Advent of Code 2026](https://adventofcode.com/2026), geschrieben, um Rust zu lernen.

## Aufbau

```
src/lib.rs          gemeinsame Helfer (read_input)
src/bin/dayXX.rs    eine eigenständige Binary pro Tag, mit part1, part2 und Tests
templates/day.rs    Vorlage für neue Tage
scripts/new-day.sh  legt einen Tag an und lädt das Input
inputs/             Puzzle-Inputs (nicht im Repo, siehe unten)
```

## Ablauf pro Tag

1. Tag anlegen: `task new -- 8` (oder `./scripts/new-day.sh 8`).
   Das erzeugt `src/bin/day08.rs` und lädt `inputs/day08.txt`, wenn `AOC_SESSION` gesetzt ist.
2. Das Beispiel aus der Aufgabe in `EXAMPLE` einfügen, das erwartete Ergebnis in den Test schreiben
   und das `#[ignore]` entfernen.
3. `task test -- 8` (bzw. `cargo test --bin day08`) so lange, bis der Test grün ist.
4. Mit dem echten Input lösen: `task run -- 8` (bzw. `cargo run --release --bin day08`).
5. Für Teil 2 dasselbe noch einmal.

Vor dem Commit: `task check` (`cargo fmt`, `cargo clippy`, `cargo test`), die CI macht dasselbe.

## Input automatisch laden

Advent of Code bittet darum, die persönlichen Inputs nicht zu veröffentlichen,
deshalb ignoriert `.gitignore` den Ordner `inputs/`.

Zum automatischen Laden den Wert des Cookies `session` von adventofcode.com
(Browser-Entwicklertools → Speicher/Cookies) in eine `.env` eintragen:

```bash
cp .env.example .env
# AOC_SESSION=53616c7465645f5f...
```

Die `.env` ist ebenfalls ignoriert.

## Nützlich beim Lernen

- [The Rust Book](https://doc.rust-lang.org/book/) und [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [`std`-Doku](https://doc.rust-lang.org/std/), vor allem `str` (`lines`, `split`, `parse`), `Iterator`, `HashMap`, `HashSet`, `VecDeque`
- `cargo clippy` schlägt oft die idiomatischere Schreibweise vor
- Abhängigkeiten nach Bedarf mit `cargo add` (z. B. `itertools`, `regex`)
