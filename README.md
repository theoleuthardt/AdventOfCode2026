# Advent of Code 2026 in Rust 🦀🎄

My solutions for [Advent of Code 2026](https://adventofcode.com/2026), written to learn Rust.

## Layout

```
src/lib.rs          shared helpers (read_input)
src/bin/dayXX.rs    one standalone binary per day, with part1, part2 and tests
templates/day.rs    template for new days
scripts/new-day.sh  creates a day and downloads its input
inputs/             puzzle inputs (not committed, see below)
```

## Workflow per day

1. Create the day: `task new -- 8` (or `./scripts/new-day.sh 8`).
   This creates `src/bin/day08.rs` and downloads `inputs/day08.txt` if `AOC_SESSION` is set.
   For a day that already exists, it only fetches the missing input.
2. Paste the puzzle's example into `EXAMPLE`, put the expected answer into the test
   and remove the `#[ignore]`.
3. Run `task test -- 8` (or `cargo test --bin day08`) until the test passes.
4. Solve it with the real input: `task run -- 8` (or `cargo run --release --bin day08`).
5. Repeat for part 2.

Before committing: `task check` (`cargo fmt`, `cargo clippy`, `cargo test`); CI runs the same.

## Fetching inputs automatically

Advent of Code asks not to publish personal inputs, so `.gitignore` excludes `inputs/`.

To download inputs automatically, put the value of the `session` cookie from adventofcode.com
(browser dev tools → storage/cookies) into a `.env`:

```bash
cp .env.example .env
# AOC_SESSION=53616c7465645f5f...
```

`.env` is ignored as well.

## Learning resources

- [The Rust Book](https://doc.rust-lang.org/book/) and [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [`std` docs](https://doc.rust-lang.org/std/), especially `str` (`lines`, `split`, `parse`), `Iterator`, `HashMap`, `HashSet`, `VecDeque`
- `cargo clippy` often suggests the more idiomatic way to write something
- Add dependencies as needed with `cargo add` (e.g. `itertools`, `regex`)
