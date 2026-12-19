#!/usr/bin/env bash
set -euo pipefail

source_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
target_dir="$data_home/aero-on-linux"
bin_dir="$HOME/.local/bin"
hypr_dir="$config_home/hypr"

for command_name in quickshell hyprctl; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        printf 'Required command not found: %s\n' "$command_name" >&2
        exit 1
    fi
done

mkdir -p "$target_dir/shell" "$target_dir/assets" "$target_dir/hyprland" "$target_dir/scripts" "$bin_dir" "$hypr_dir"
cp "$source_dir/shell/"*.qml "$target_dir/shell/"
cp "$source_dir/assets/aero-wallpaper.png" "$target_dir/assets/"
cp "$source_dir/hyprland/aero.conf" "$target_dir/hyprland/"
cp "$source_dir/scripts/run.sh" "$source_dir/scripts/generate_wallpaper.py" "$target_dir/scripts/"
chmod +x "$target_dir/scripts/run.sh" "$target_dir/scripts/generate_wallpaper.py"

printf '#!/usr/bin/env bash\nexec %q "$@"\n' "$target_dir/scripts/run.sh" > "$bin_dir/aero-on-linux"
chmod +x "$bin_dir/aero-on-linux"
printf 'source = %s\n' "$target_dir/hyprland/aero.conf" > "$hypr_dir/aero-on-linux.conf"

cat <<EOF
Installed Aero on Linux in $target_dir

Add this line to $hypr_dir/hyprland.conf if it is not present:
source = $hypr_dir/aero-on-linux.conf

Restart Hyprland, or run $bin_dir/aero-on-linux once in the current session.
EOF
