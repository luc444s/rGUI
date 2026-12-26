#!/usr/bin/env bash
set -euo pipefail
# Each process gets its own five-second idle sample; no compositor attribution.
# Outputs are observations, not stability guarantees.
for count in 0 1 5 30; do
    echo "case=labels-$count"
    benchmarks/measure.sh font-demo 5 '' --labels "$count"
done
echo "case=256-updates-and-100000-measurements"
benchmarks/measure.sh font-demo 5 '' --labels 1 --updates --measure
echo "case=256-strike-switches"
benchmarks/measure.sh font-demo 5 '' --labels 1 --switch-sizes
