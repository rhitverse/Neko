#!/bin/sh
# Installs Neko, or updates it to the newest version. Your wallpapers and settings are kept.
set -eu

main() {
  folder="${MADO_APPS:-/Applications}"
  app="$folder/Neko.app"

  [ "$(uname)" = Darwin ] || stop "Neko only works on the Mac for now."
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || stop "Neko needs macOS 13 or later."
  [ -w "$folder" ] || stop "You can't add apps to $folder. Try again from an administrator account."

  work="$(mktemp -d)"
  trap 'hdiutil detach -quiet "$work/disk" 2>/dev/null || true; rm -rf "$work"' EXIT

  echo "Downloading Neko. It can take a minute to start."
  curl -fL --progress-bar https://github.com/rhitverse/neko/releases/latest/download/Neko.dmg -o "$work/Neko.dmg"
  mkdir "$work/disk"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/disk" "$work/Neko.dmg"
  codesign --verify --deep --strict "$work/disk/Neko.app" || stop "The download is damaged. Please try again."

  pkill -f "^$app/Contents/MacOS/neko" && sleep 2 || true
  rsync -a --delete "$work/disk/Neko.app/" "$app/"
  open "$app"
  echo "Neko is installed. Look for the app in the menu bar."
}

stop() { echo "$1" >&2; exit 1; }

main
