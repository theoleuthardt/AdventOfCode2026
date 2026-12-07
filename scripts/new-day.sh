#!/usr/bin/env bash
# Creates src/bin/dayXX.rs from the template and downloads the input
# when AOC_SESSION (the session cookie from adventofcode.com) is set.
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]]; then
  echo "Usage: $0 <day>" >&2
  exit 1
fi

day=$((10#$1))
padded=$(printf "%02d" "$day")
root=$(cd "$(dirname "$0")/.." && pwd)
src="$root/src/bin/day$padded.rs"
input="$root/inputs/day$padded.txt"

if [[ -e $src ]]; then
  echo "$src already exists, leaving it untouched."
else
  mkdir -p "$root/src/bin"
  sed "s/{{DAY}}/$day/g" "$root/templates/day.rs" > "$src"
  echo "Created src/bin/day$padded.rs"
fi

if [[ -f $root/.env ]]; then
  set -a
  source "$root/.env"
  set +a
fi

if [[ -s $input ]]; then
  echo "Input inputs/day$padded.txt is already there."
elif [[ -n ${AOC_SESSION:-} ]]; then
  curl -fsS --cookie "session=$AOC_SESSION" \
    -A "github.com/theoleuthardt/AdventOfCode2026 (scripts/new-day.sh)" \
    "https://adventofcode.com/2026/day/$day/input" -o "$input"
  echo "Downloaded inputs/day$padded.txt"
else
  echo "AOC_SESSION is not set: save the input to inputs/day$padded.txt yourself."
fi
