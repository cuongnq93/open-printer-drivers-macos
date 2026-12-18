#!/bin/sh
# Install one driver from this project.
# Usage:  cargo build --release -p <FILTER_CRATE>     (regular user, no sudo)
#         sudo scripts/install.sh <driver> <printer-ip> [queue-name]
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/scripts/common.sh"

load_driver install.sh "${1:-}"
IP=${2:?"install.sh: missing printer IP address"}
QUEUE=${3:-$DEFAULT_QUEUE}
BIN="$ROOT/target/release/$FILTER_BIN"
[ -x "$BIN" ] || { echo "install.sh: not built yet - run 'cargo build --release -p $FILTER_CRATE' first" >&2; exit 1; }
require_root install.sh

install -d -o root -g wheel -m 755 /Library/Printers/OpenPrinterDrivers "$FILTER_DIR"
mkdir -p "$PPD_DIR"
install -o root -g wheel -m 755 "$BIN" "$FILTER_DIR/$FILTER_BIN"
install -o root -g wheel -m 644 "$DRIVER_DIR/macos/$PPD" "$PPD_DIR/$PPD"
lpadmin -p "$QUEUE" -E -v "socket://$IP:9100" -P "$PPD_DIR/$PPD" \
  -o printer-is-shared=false -o printer-error-policy=abort-job

# Remove the install from before the repo restructure (filter was in /Library/Printers/OpenT700W).
if [ -d /Library/Printers/OpenT700W ]; then
  rm -rf /Library/Printers/OpenT700W
  echo "Removed old install /Library/Printers/OpenT700W"
fi
echo "Installed $1: queue $QUEUE -> socket://$IP:9100"
