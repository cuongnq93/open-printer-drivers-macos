# Shared helpers for install.sh and uninstall.sh. Sourced, never run directly.
# Set ROOT (the repo root) before sourcing.
FILTER_DIR=/Library/Printers/OpenPrinterDrivers/Filter
PPD_DIR=/Library/Printers/PPDs/Contents/Resources

list_drivers() {
  for conf in "$ROOT"/drivers/*/macos/install.conf; do
    [ -f "$conf" ] && basename "$(dirname "$(dirname "$conf")")"
  done | tr '\n' ' ' | sed 's/ $//'
}

# load_driver <script-name> <driver>: validate the driver name, then source its install.conf.
load_driver() {
  case $2 in
    "" | */* | .*) conf= ;;
    *) conf="$ROOT/drivers/$2/macos/install.conf" ;;
  esac
  if [ -z "$conf" ] || [ ! -f "$conf" ]; then
    echo "$1: no such driver '$2' (available: $(list_drivers))" >&2
    exit 1
  fi
  LEGACY_NAME=
  # shellcheck disable=SC1090
  . "$conf"
  case ${FILTER_BIN:-} in "" | . | .. | */*) echo "$1: FILTER_BIN in $conf must be a non-empty name without '/'" >&2; exit 1 ;; esac
  case ${PPD:-} in "" | . | .. | */*) echo "$1: PPD in $conf must be a non-empty file name without '/'" >&2; exit 1 ;; esac
  DRIVER_DIR="$ROOT/drivers/$2"
}

require_root() {
  [ "$(id -u)" -eq 0 ] || { echo "$1: must be run with sudo" >&2; exit 1; }
}

# remove_legacy_dir: remove /Library/Printers/$LEGACY_NAME (optional install.conf key) if it is a real directory.
# LEGACY_NAME is a single directory name; anything unsafe is skipped with a warning.
remove_legacy_dir() {
  n=${LEGACY_NAME:-}
  [ -n "$n" ] || return 0
  case $n in
    *[!A-Za-z0-9._-]* | .*) ok=no ;;
    *) ok=yes ;;
  esac
  if [ "$ok" = yes ]; then
    case $(printf '%s' "$n" | tr '[:upper:]' '[:lower:]') in
      ppds | openprinterdrivers | icons | filters | plugins | library) ok=no ;;
    esac
  fi
  if [ "$ok" != yes ]; then
    echo "warning: unsafe LEGACY_NAME '$n', skipping legacy cleanup" >&2
    return 0
  fi
  d="/Library/Printers/$n"
  if [ -d "$d" ] && [ ! -L "$d" ]; then
    rm -rf -- "$d"
    echo "Removed old install $d"
  fi
}
