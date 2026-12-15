#!/usr/bin/env bash
# Rebuild components and frames, then push everything to the Doop canvas. Run from design/doop.
set -e; D=/d/Doop/doop.sh; python build.py >/dev/null
python push_components.py
for f in "01-landing 1440 6461" "02-island-states 1600 1080" "03-island-open 1600 1360" "04-pebble 1600 1180" "05-music-and-home 1600 1360" "06-first-launch-and-settings 1600 1590" "07-art-board 1600 1710"; do set -- $f
  $D push designs/$1.html --width $2 --height $3 --force 2>&1 | grep -vE '^$|^next' | head -3; done
sleep 3; mkdir -p ../mocks; for n in 01-landing 02-island-states 03-island-open 04-pebble 05-music-and-home 06-first-launch-and-settings 07-art-board; do $D screenshot designs/$n.html -o ../mocks/$n.png | tail -1; done
