#!/usr/bin/env bash
set -euo pipefail
# Usage: benchmarks/compositor-delta.sh [minimal-window|interactive|minimal-app] [compositor-pid] [--shm|--independent|--raster]
name="${1:-minimal-window}"
[[ "$name" == "minimal-window" || "$name" == "interactive" || "$name" == "minimal-app" ]] || { echo "unknown example" >&2; exit 2; }
compositor="${2:-$(pgrep -u "$(id -u)" -x 'gnome-shell|kwin_wayland|sway|weston|labwc' | head -1 || true)}"
[[ "$compositor" =~ ^[0-9]+$ && -r "/proc/$compositor/smaps_rollup" ]] || {
    echo "provide a readable compositor PID (GNOME/KWin/wlroots)" >&2; exit 2;
}
mode="${3:-}"
sample() {
    local pid="$1"
    awk '/^(Rss|Pss|Private_Clean|Private_Dirty|Shared_Clean|Shared_Dirty):/ {
        if ($1 == "Rss:") rss=$2
        if ($1 == "Pss:") pss=$2
        if ($1 == "Private_Clean:" || $1 == "Private_Dirty:") uss+=$2
        if ($1 == "Shared_Clean:" || $1 == "Shared_Dirty:") shared+=$2
    } END {printf "%d %d %d %d",rss,pss,uss,shared}' "/proc/$pid/smaps_rollup"
}
cargo build --release -p "$name" >&2
sleep 3
read -r base_rss base_pss base_uss base_shared <<< "$(sample "$compositor")"
case "$mode" in
    --shm) RGUI_DISABLE_SINGLE_PIXEL=1 "target/release/$name" & ;;
    --independent) RGUI_INDEPENDENT=1 "target/release/$name" & ;;
    --raster) RGUI_DISABLE_HYBRID=1 "target/release/$name" & ;;
    "") "target/release/$name" & ;;
    *) echo "unknown mode" >&2; exit 2 ;;
esac
client=$!
trap 'kill "$client" 2>/dev/null || :; wait "$client" 2>/dev/null || :' EXIT
sleep 5
kill -0 "$client" || { echo "client exited early" >&2; exit 1; }
read -r live_rss live_pss live_uss live_shared <<< "$(sample "$compositor")"
read -r app_rss app_pss app_uss app_shared <<< "$(sample "$client")"
kill "$client" 2>/dev/null || :
wait "$client" 2>/dev/null || :
sleep 5
read -r after_rss after_pss after_uss after_shared <<< "$(sample "$compositor")"
printf 'compositor_pid=%s example=%s mode=%s unit=KiB\n' "$compositor" "$name" "${mode:-default}"
printf 'compositor_baseline_rss_pss_uss_shared=%s %s %s %s\n' "$base_rss" "$base_pss" "$base_uss" "$base_shared"
printf 'compositor_live_rss_pss_uss_shared=%s %s %s %s\n' "$live_rss" "$live_pss" "$live_uss" "$live_shared"
printf 'compositor_after_rss_pss_uss_shared=%s %s %s %s\n' "$after_rss" "$after_pss" "$after_uss" "$after_shared"
printf 'compositor_live_minus_baseline_rss_pss_uss_shared=%s %s %s %s\n' \
    "$((live_rss-base_rss))" "$((live_pss-base_pss))" "$((live_uss-base_uss))" "$((live_shared-base_shared))"
printf 'client_live_rss_pss_uss_shared=%s %s %s %s\n' "$app_rss" "$app_pss" "$app_uss" "$app_shared"
echo 'Snapshot deltas include unrelated compositor activity; repeat with an otherwise idle desktop.'
