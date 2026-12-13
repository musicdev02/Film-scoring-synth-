#!/usr/bin/env bash
# Render the built-in film cues and a few preset auditions to ./demos/out/*.wav (git-ignored)
# and print a numeric listening report for each.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release -p filmsynth-cli >/dev/null
FS=target/release/filmsynth
OUT=demos/out
mkdir -p "$OUT"

for cue in $($FS demos | awk '{print $1}'); do
  $FS render --demo "$cue" --out "$OUT/$cue.wav" --check
done

# single-preset auditions (a phrase chosen by preset category)
for p in "Vast Strings" "Braam Classic" "Glass Bells" "Choir of Ghosts" "Sub Growl" "Riser Four Bars"; do
  f="$OUT/$(echo "$p" | tr 'A-Z ' 'a-z-').wav"
  $FS render --preset "$p" --out "$f" --check
done

# macro example: the same preset darkened and given more space
# (note: adding --articulation staccato here would turn the held pad into
# 0.18 s plucks over a long-silence render — measured -42.9 dBFS RMS, a
# misleading demo; staccato shines on short-note phrases instead)
$FS render --preset "Vast Strings" --macro darkness=0.8 --macro space=0.6 \
  --out "$OUT/vast-strings-dark.wav" --check

echo
echo "rendered to $OUT/"
