#!/usr/bin/env bash
# Legt src/bin/dayXX.rs aus der Vorlage an und lädt das Input,
# wenn AOC_SESSION (Session-Cookie von adventofcode.com) gesetzt ist.
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]]; then
  echo "Aufruf: $0 <tag>" >&2
  exit 1
fi

day=$((10#$1))
padded=$(printf "%02d" "$day")
root=$(cd "$(dirname "$0")/.." && pwd)
src="$root/src/bin/day$padded.rs"
input="$root/inputs/day$padded.txt"

if [[ -e $src ]]; then
  echo "$src gibt es schon, lasse ihn unverändert."
else
  sed "s/{{DAY}}/$day/g" "$root/templates/day.rs" > "$src"
  echo "Angelegt: src/bin/day$padded.rs"
fi

if [[ -f $root/.env ]]; then
  set -a
  source "$root/.env"
  set +a
fi

if [[ -s $input ]]; then
  echo "Input inputs/day$padded.txt ist schon da."
elif [[ -n ${AOC_SESSION:-} ]]; then
  curl -fsS --cookie "session=$AOC_SESSION" \
    -A "github.com/theoleuthardt/AdventOfCode2026 (scripts/new-day.sh)" \
    "https://adventofcode.com/2026/day/$day/input" -o "$input"
  echo "Input geladen: inputs/day$padded.txt"
else
  echo "AOC_SESSION ist nicht gesetzt: Input selbst in inputs/day$padded.txt speichern."
fi
