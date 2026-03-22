# null-browser test notes

## Testing with hyprctl sendshortcut

IMPORTANT: Use UPPERCASE key names when testing with `hyprctl dispatch sendshortcut`.
CEF registers accelerators with virtual key codes (VK_*) which are uppercase.

```bash
# CORRECT:
hyprctl dispatch sendshortcut "CTRL, L, address:$ADDR"
hyprctl dispatch sendshortcut "CTRL, T, address:$ADDR"
hyprctl dispatch sendshortcut ", escape, address:$ADDR"

# WRONG (will send different key codes):
hyprctl dispatch sendshortcut "CTRL, l, address:$ADDR"   # different key!
hyprctl dispatch sendshortcut "CTRL, t, address:$ADDR"   # different key!
```

## Known limitations of sendshortcut testing

- Lowercase key names send different VK codes than uppercase
- Modifier combos like `CTRL SHIFT` may not work reliably
- Number keys (`1-9`) may not be recognized by sendshortcut
- Panel j/k/d keys (no modifier) may not trigger through sendshortcut
- These are sendshortcut limitations, not browser bugs
