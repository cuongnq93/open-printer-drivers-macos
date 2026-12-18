#!/bin/sh
# Uninstall one driver from this project. Usage: sudo scripts/uninstall.sh <driver> [queue-name]
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/scripts/common.sh"

load_driver uninstall.sh "${1:-}"
QUEUE=${2:-$DEFAULT_QUEUE}
require_root uninstall.sh

lpadmin -x "$QUEUE" 2>/dev/null || echo "uninstall.sh: queue $QUEUE does not exist (skipping)"
rm -f "$FILTER_DIR/$FILTER_BIN" "$PPD_DIR/$PPD"
rmdir "$FILTER_DIR" /Library/Printers/OpenPrinterDrivers 2>/dev/null || true
remove_legacy_dir
echo "Uninstalled $1"
