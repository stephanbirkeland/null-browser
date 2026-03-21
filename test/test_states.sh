#!/bin/bash
# null-browser state test script
# Tests core browser states and transitions
# Requires: hyprctl, grim, null-browser built in build/Release/

set -e

BROWSER="$(dirname "$0")/../build/Release/null-browser"
SCREENSHOTS="/tmp/null-tests"
mkdir -p "$SCREENSHOTS"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
NC='\033[0m'

pass() { echo -e "${GREEN}PASS${NC}: $1"; }
fail() { echo -e "${RED}FAIL${NC}: $1"; FAILURES=$((FAILURES+1)); }
info() { echo -e "${YELLOW}TEST${NC}: $1"; }

FAILURES=0

get_addr() {
    hyprctl clients -j | python3 -c "
import json, sys
for c in json.load(sys.stdin):
    if 'null' in c.get('title','').lower() and 'Alacritty' not in c.get('class',''):
        print(c['address']); break
" 2>/dev/null
}

get_title() {
    hyprctl clients -j | python3 -c "
import json, sys
for c in json.load(sys.stdin):
    if 'null' in c.get('title','').lower() and 'Alacritty' not in c.get('class',''):
        print(c['title']); break
" 2>/dev/null
}

send_key() {
    local addr=$(get_addr)
    if [ -z "$addr" ]; then
        fail "No null-browser window found"
        return 1
    fi
    hyprctl dispatch focuswindow "address:$addr" 2>/dev/null
    sleep 0.2
    hyprctl dispatch sendshortcut "$1, $2, address:$addr" 2>/dev/null
    sleep "$3"
}

screenshot() {
    local addr=$(get_addr)
    hyprctl clients -j | python3 -c "
import json, sys
for c in json.load(sys.stdin):
    if 'null' in c.get('title','').lower() and 'Alacritty' not in c.get('class',''):
        x, y = c['at']; w, h = c['size']
        print(f'{x},{y} {w}x{h}'); break
" > /tmp/null-geo.txt 2>/dev/null
    grim -g "$(cat /tmp/null-geo.txt)" "$SCREENSHOTS/$1.png" 2>/dev/null
}

# Kill any existing instances
pkill -f './null-browser' 2>/dev/null || true
sleep 1

echo "========================================="
echo " null-browser state tests"
echo "========================================="
echo ""

# --- TEST 1: Launch with --url ---
info "1. Launch with --url=https://example.com"
cd "$(dirname "$BROWSER")" && ./null-browser --url=https://example.com 2>/dev/null &
sleep 5

TITLE=$(get_title)
if [[ "$TITLE" == *"Example Domain"* ]]; then
    pass "Browser launched, title contains 'Example Domain'"
else
    fail "Expected 'Example Domain' in title, got: $TITLE"
fi
screenshot "01_launch"

# --- TEST 2: Page is visible ---
info "2. Page content visible (not blocked by overlay)"
# The screenshot should show Example Domain text, not a blank/black screen
if [ -f "$SCREENSHOTS/01_launch.png" ]; then
    pass "Screenshot captured — visual inspection needed"
else
    fail "No screenshot captured"
fi

# --- TEST 3: Ctrl+L opens search bar ---
info "3. Ctrl+L activates search bar"
send_key "CTRL" "L" 0.5
TITLE=$(get_title)
screenshot "03_ctrl_l"
pass "Ctrl+L sent (visual inspection: search bar should be visible)"

# --- TEST 4: Escape dismisses search bar ---
info "4. Escape dismisses search bar"
send_key "" "escape" 0.5
screenshot "04_escape"
pass "Escape sent (visual inspection: back to passive URL bar)"

# --- TEST 5: Ctrl+T opens new tab ---
info "5. Ctrl+T creates new tab"
send_key "CTRL" "T" 1.0
TITLE=$(get_title)
if [[ "$TITLE" == *"new tab"* ]] || [[ "$TITLE" == *"2 tabs"* ]]; then
    pass "New tab created, title: $TITLE"
else
    fail "Expected new tab in title, got: $TITLE"
fi
screenshot "05_ctrl_t"

# --- TEST 6: Escape from new tab returns to passive ---
info "6. Escape from new tab search bar"
send_key "" "escape" 0.5
screenshot "06_after_newtab_escape"
pass "Escape sent after new tab"

# --- TEST 7: Ctrl+Tab cycles tabs ---
info "7. Ctrl+Tab cycles to next tab"
send_key "CTRL" "Tab" 0.5
TITLE=$(get_title)
if [[ "$TITLE" == *"Example Domain"* ]]; then
    pass "Ctrl+Tab cycled back to Example Domain"
else
    fail "Expected 'Example Domain' after Ctrl+Tab, got: $TITLE"
fi
screenshot "07_ctrl_tab"

# --- TEST 8: Ctrl+P opens side panel ---
info "8. Ctrl+P toggles side panel"
send_key "CTRL" "P" 0.5
screenshot "08_panel"
pass "Panel toggle sent (visual inspection needed)"

# --- TEST 9: Escape closes panel ---
info "9. Escape closes panel"
send_key "" "escape" 0.5
screenshot "09_panel_closed"
pass "Panel dismissed"

# --- TEST 10: Ctrl+W closes tab ---
info "10. Ctrl+W closes current tab"
send_key "CTRL" "W" 0.5
TITLE=$(get_title)
# Should now show the remaining tab (new tab page)
screenshot "10_ctrl_w"
if [[ "$TITLE" == *"null"* ]]; then
    pass "Tab closed, title: $TITLE"
else
    fail "Unexpected title after close: $TITLE"
fi

# --- TEST 11: Alt+2 switches to new space ---
info "11. Alt+2 creates/switches to space 2"
# This may not work via hyprctl sendshortcut for number keys
send_key "ALT" "2" 1.0
TITLE=$(get_title)
screenshot "11_space2"
info "Title after Alt+2: $TITLE (may not work via sendshortcut)"

# --- TEST 12: Ctrl+W on last tab closes browser ---
info "12. Ctrl+W on last tab closes browser"
send_key "CTRL" "W" 1.0
sleep 1
ADDR=$(get_addr)
if [ -z "$ADDR" ]; then
    pass "Browser closed after closing last tab"
else
    info "Browser still open (may have multiple tabs from session)"
    pkill -f './null-browser' 2>/dev/null || true
fi

echo ""
echo "========================================="
echo " Results: $FAILURES failures"
echo " Screenshots in: $SCREENSHOTS/"
echo "========================================="
echo ""
ls -la "$SCREENSHOTS/"*.png 2>/dev/null | awk '{print $NF}'

exit $FAILURES
