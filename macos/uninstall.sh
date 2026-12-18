#!/bin/sh
# Gỡ driver OpenT700W. Dùng: sudo macos/uninstall.sh [tên-hàng-đợi]
set -eu
[ "$(id -u)" -eq 0 ] || { echo "uninstall.sh: cần chạy bằng sudo" >&2; exit 1; }
QUEUE=${1:-DCP_T700W}
lpadmin -x "$QUEUE" 2>/dev/null || echo "uninstall.sh: không có hàng đợi $QUEUE (bỏ qua)"
rm -f /Library/Printers/OpenT700W/Filter/rastertobrt700w /Library/Printers/PPDs/Contents/Resources/OpenT700W.ppd
rmdir /Library/Printers/OpenT700W/Filter /Library/Printers/OpenT700W 2>/dev/null || true
echo "Đã gỡ OpenT700W"
