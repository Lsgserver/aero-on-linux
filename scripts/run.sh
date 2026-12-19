#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

for command_name in quickshell hyprctl; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        printf 'Required command not found: %s\n' "$command_name" >&2
        exit 1
    fi
done

if [[ -z "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]]; then
    printf 'aero-on-linux must be started inside a Hyprland Wayland session.\n' >&2
    exit 1
fi

runtime_dir="${XDG_RUNTIME_DIR:-/tmp}/aero-on-linux-${UID}"
mkdir -p "$runtime_dir"
chmod 700 "$runtime_dir"

wallpaper="$root_dir/assets/aero-wallpaper.png"
if [[ ! -f "$wallpaper" ]]; then
    python3 "$root_dir/scripts/generate_wallpaper.py" --output "$wallpaper"
fi

cat > "$runtime_dir/hyprpaper.conf" <<EOF
preload = $wallpaper
wallpaper = ,$wallpaper
splash = false
EOF

if command -v hyprpaper >/dev/null 2>&1; then
    wallpaper_pid=""
    if [[ -f "$runtime_dir/hyprpaper.pid" ]]; then
        read -r wallpaper_pid < "$runtime_dir/hyprpaper.pid" || true
    fi
    if [[ -z "$wallpaper_pid" ]] || ! kill -0 "$wallpaper_pid" 2>/dev/null; then
        hyprpaper -c "$runtime_dir/hyprpaper.conf" > "$runtime_dir/hyprpaper.log" 2>&1 &
        wallpaper_pid=$!
        printf '%s\n' "$wallpaper_pid" > "$runtime_dir/hyprpaper.pid"
    fi
else
    printf 'Optional command not found: hyprpaper; continuing without wallpaper.\n' >&2
fi

exec quickshell --path "$root_dir/shell"
