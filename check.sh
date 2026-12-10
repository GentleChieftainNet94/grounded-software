#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# a4jv-b41a
