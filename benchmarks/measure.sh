#!/usr/bin/env bash
set -euo pipefail
# Usage: benchmarks/measure.sh minimal-window 10 [--shm]
name="${1:-minimal-window}"
seconds="${2:-10}"
mode="${3:-}"
[[ "$name" =~ ^(minimal-window|minimal-app|rectangles|interactive|font-demo|app-example|rfiles)$ ]] || { echo "unknown example" >&2; exit 2; }
[[ "$seconds" =~ ^[0-9]+$ ]] && (( seconds >= 5 )) || { echo "sample interval must be >= 5 seconds" >&2; exit 2; }
cargo build --release -p "$name" >&2
if [[ "$mode" == "--shm" ]]; then
    RGUI_DISABLE_SINGLE_PIXEL=1 "target/release/$name" "${@:4}" &
else
    "target/release/$name" "${@:4}" &
fi
pid=$!
trap 'kill "$pid" 2>/dev/null || :; wait "$pid" 2>/dev/null || :' EXIT
sleep 2
kill -0 "$pid" || { echo "application exited early" >&2; exit 1; }
hybrid_label="enabled-if-supported"
if [[ -n "${RGUI_DISABLE_HYBRID:-}" ]]; then hybrid_label="disabled"; fi
echo "example=$name mode=${mode:---single-pixel-if-available} hybrid=$hybrid_label pid=$pid interval=$seconds seconds"
echo "binary_bytes=$(stat -c %s "target/release/$name")"
echo "threads=$(awk '/^Threads:/ {print $2}' "/proc/$pid/status")"
echo "shm_mapped_kb=$(awk '/memfd:rgui-shm/ {getline; if ($1 == "Size:") sum += $2} END {print sum+0}' "/proc/$pid/smaps")"
awk '/^(Rss|Pss|Pss_Anon|Pss_File|Pss_Shmem|Private_Clean|Private_Dirty|Shared_Clean|Shared_Dirty):/ {print}' "/proc/$pid/smaps_rollup"
before=$(awk '{print $10, $12, $14, $15}' "/proc/$pid/stat")
switch_before=$(awk '/^(voluntary_ctxt_switches|nonvoluntary_ctxt_switches):/ {sum += $2} END {print sum+0}' "/proc/$pid/status")
sleep "$seconds"
after=$(awk '{print $10, $12, $14, $15}' "/proc/$pid/stat")
switch_after=$(awk '/^(voluntary_ctxt_switches|nonvoluntary_ctxt_switches):/ {sum += $2} END {print sum+0}' "/proc/$pid/status")
echo "stat_before_minflt_majflt_utime_stime=$before"
echo "stat_after_minflt_majflt_utime_stime=$after"
echo "context_switches_delta=$((switch_after-switch_before))"
echo "cpu_ticks_per_second=$(getconf CLK_TCK)"
echo "Optional: pidstat -u -w -p $pid 1 $seconds; perf stat -p $pid -e context-switches,page-faults -- sleep $seconds"
echo "Optional: strace -f -c -p $pid (requires ptrace permission)"
