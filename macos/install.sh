#!/bin/sh
# Cài driver OpenT700W cho Brother DCP-T700W.
# Dùng:  cargo build --release -p rastertobrt700w   (chạy bằng user thường, không sudo)
#        sudo macos/install.sh <ip-máy-in> [tên-hàng-đợi]
set -eu
[ "$(id -u)" -eq 0 ] || { echo "install.sh: cần chạy bằng sudo" >&2; exit 1; }
IP=${1:?"install.sh: thiếu địa chỉ IP máy in"}
QUEUE=${2:-DCP_T700W}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
BIN="$ROOT/target/release/rastertobrt700w"
FILTER_DIR=/Library/Printers/OpenT700W/Filter
PPD_DIR=/Library/Printers/PPDs/Contents/Resources
PPD="$PPD_DIR/OpenT700W.ppd"

[ -x "$BIN" ] || { echo "install.sh: chưa build — chạy 'cargo build --release -p rastertobrt700w' trước" >&2; exit 1; }

install -d -o root -g wheel -m 755 "$FILTER_DIR"
mkdir -p "$PPD_DIR"
install -o root -g wheel -m 755 "$BIN" "$FILTER_DIR/rastertobrt700w"
install -o root -g wheel -m 644 "$ROOT/macos/OpenT700W.ppd" "$PPD"
lpadmin -p "$QUEUE" -E -v "socket://$IP:9100" -P "$PPD" -o printer-is-shared=false -o printer-error-policy=abort-job
echo "Đã cài hàng đợi $QUEUE → socket://$IP:9100"
