# Shared helpers for install.sh and uninstall.sh. Sourced, never run directly.
# Set ROOT (the repo root) before sourcing.
FILTER_DIR=/Library/Printers/OpenPrinterDrivers/Filter
PPD_DIR=/Library/Printers/PPDs/Contents/Resources

list_drivers() {
  for conf in "$ROOT"/drivers/*/macos/install.conf; do
    [ -f "$conf" ] && basename "$(dirname "$(dirname "$conf")")"
  done | tr '\n' ' '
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
  # shellcheck disable=SC1090
  . "$conf"
  DRIVER_DIR="$ROOT/drivers/$2"
}

require_root() {
  [ "$(id -u)" -eq 0 ] || { echo "$1: must be run with sudo" >&2; exit 1; }
}
