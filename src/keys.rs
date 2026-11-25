//! Key event normalisation. Pure.
//!
//! `key` is the layout-aware character a key produced ("t", "?", "¡") and
//! `code` the physical key ("KeyT", "Digit1"), as in a DOM KeyboardEvent.

/// A key-down as reported by page.js.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyEv {
    pub key: String,
    pub code: String,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub repeat: bool,
}

/// How the leader is configured: a modifier tapped alone, or a chord.
#[derive(Clone, Debug, PartialEq)]
pub enum Leader {
    /// `KeyboardEvent.code` of the modifier, e.g. "AltLeft".
    Tap(String),
    /// Canonical chord, e.g. "Ctrl+Space".
    Chord(String),
}

/// Keys that only modify other keys. A dead key is not one: it is a real press.
pub fn is_modifier_key(key: &str) -> bool {
    matches!(key, "Shift" | "Control" | "Alt" | "Meta" | "AltGraph" | "CapsLock" | "Fn")
}

fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

fn is_letter(c: char) -> bool {
    !c.to_lowercase().eq(c.to_uppercase())
}

fn prefix(ev: &KeyEv, with_shift: bool) -> String {
    let mut s = String::new();
    for (on, name) in [(ev.ctrl, "Ctrl+"), (ev.alt, "Alt+"), (with_shift && ev.shift, "Shift+"), (ev.meta, "Meta+")] {
        if on {
            s.push_str(name);
        }
    }
    s
}

/// Canonical name of a named event key.
fn event_key_name(key: &str) -> &str {
    match key {
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "Esc" => "Escape",
        "Return" => "Enter",
        other => other,
    }
}

/// Canonical name of a key as written in settings, any case.
fn setting_key_name(lower: &str) -> Option<&'static str> {
    Some(match lower {
        "space" | "spacebar" => "Space",
        "plus" => "Plus",
        "left" | "arrowleft" => "Left",
        "right" | "arrowright" => "Right",
        "up" | "arrowup" => "Up",
        "down" | "arrowdown" => "Down",
        "esc" | "escape" => "Escape",
        "return" | "enter" => "Enter",
        "tab" => "Tab",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "insert" | "ins" => "Insert",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        _ => return None,
    })
}

/// "KeyT" -> 'T', "Digit4" -> '4'.
fn code_suffix(code: &str, lead: &str, ok: fn(&char) -> bool) -> Option<char> {
    code.strip_prefix(lead).and_then(single_char).filter(ok)
}

/// The canonical chord strings an event may match, most specific first.
///
/// Two readings are produced because layouts differ: one from the character
/// the key produces (so "Mod+Plus" works where + has its own key) and one from
/// the physical key (so "Alt+1" works on macOS, where Option+1 types a symbol).
pub fn chord_candidates(ev: &KeyEv) -> Vec<String> {
    let mut out = Vec::with_capacity(2);
    let k = ev.key.as_str();
    let single = single_char(k);
    match single {
        Some(c) if is_letter(c) => out.push(prefix(ev, true) + &c.to_uppercase().collect::<String>()),
        Some(' ') => out.push(prefix(ev, true) + "Space"),
        // Shift is already part of a symbol such as "?" or "+".
        Some('+') => out.push(prefix(ev, false) + "Plus"),
        Some(_) => out.push(prefix(ev, false) + k),
        None if !k.is_empty() && k != "Dead" && !is_modifier_key(k) => out.push(prefix(ev, true) + event_key_name(k)),
        None => {}
    }
    // The physical reading is a fallback for keys whose character says nothing
    // useful (Option+1 = "¡", a Cyrillic letter, a dead key). When the key
    // already produced a plain ASCII character that character wins, otherwise
    // Ctrl+A on AZERTY (physical KeyQ) would also read as Ctrl+Q.
    let ascii = single.is_some_and(|c| ('!'..='~').contains(&c));
    let alnum = single.is_some_and(|c| c.is_ascii_alphanumeric());
    let physical = if let Some(letter) = code_suffix(&ev.code, "Key", char::is_ascii_uppercase) {
        (!ascii).then_some(letter)
    } else if alnum {
        None
    } else {
        code_suffix(&ev.code, "Digit", char::is_ascii_digit).or(match ev.code.as_str() {
            "BracketLeft" => Some('['),
            "BracketRight" => Some(']'),
            _ => None,
        })
    };
    if let Some(p) = physical {
        let mut c = prefix(ev, true);
        c.push(p);
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// Normalise a chord written in settings ("mod+shift+t") to canonical form.
/// "Mod" is Cmd on macOS and Ctrl elsewhere. `None` when unparseable.
pub fn normalize_chord(text: &str, mac: bool) -> Option<String> {
    let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
    // "Ctrl++" splits into two empty final parts: the plus key.
    if parts.len() > 1 && parts[parts.len() - 1].is_empty() && parts[parts.len() - 2].is_empty() {
        parts.truncate(parts.len() - 2);
        parts.push("Plus");
    }
    let key = parts.pop().filter(|k| !k.is_empty())?;
    // Ctrl, Alt, Shift, Meta: the canonical order.
    let mut mods = [false; 4];
    for raw in parts {
        let i = match raw.to_lowercase().as_str() {
            "mod" => {
                if mac {
                    3
                } else {
                    0
                }
            }
            "ctrl" | "control" => 0,
            "alt" | "option" | "opt" => 1,
            "shift" => 2,
            "meta" | "cmd" | "command" | "super" | "win" => 3,
            _ => return None,
        };
        mods[i] = true;
    }
    let mut out = String::new();
    for (on, name) in mods.iter().zip(["Ctrl+", "Alt+", "Shift+", "Meta+"]) {
        if *on {
            out.push_str(name);
        }
    }
    let lower = key.to_lowercase();
    if let Some(c) = single_char(key) {
        out.extend(c.to_uppercase());
    } else if let Some(name) = setting_key_name(&lower) {
        out.push_str(name);
    } else if is_function_key(&lower) {
        out.push_str(&key.to_uppercase());
    } else {
        let mut chars = key.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    Some(out)
}

fn is_function_key(lower: &str) -> bool {
    lower
        .strip_prefix('f')
        .is_some_and(|n| (1..=2).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The key as used inside a leader sequence or hint mode: the typed character
/// (case-sensitive), or a name for a few control keys. `None` when the event is
/// not a plain key press.
pub fn bare_key(ev: &KeyEv) -> Option<String> {
    if ev.ctrl || ev.meta {
        return None;
    }
    match single_char(&ev.key) {
        Some(' ') => Some("Space".into()),
        Some(_) => Some(ev.key.clone()),
        None => matches!(ev.key.as_str(), "Escape" | "Enter" | "Backspace" | "Tab").then(|| ev.key.clone()),
    }
}

/// Human-readable form of a canonical chord for the current platform.
pub fn display_chord(chord: &str, mac: bool) -> String {
    if !mac {
        return chord.to_string();
    }
    chord.replacen("Meta+", "Cmd+", 1).replacen("Alt+", "Opt+", 1)
}

/// Parse the `leader` setting: a modifier name means "tap it alone", anything
/// else is a chord. Falls back to tapping left Alt.
pub fn parse_leader(text: &str, mac: bool) -> Leader {
    let code = match text.trim().to_lowercase().as_str() {
        "alt" => "AltLeft",
        "control" | "ctrl" => "ControlLeft",
        "shift" => "ShiftLeft",
        "meta" => "MetaLeft",
        _ => return normalize_chord(text, mac).map_or_else(|| Leader::Tap("AltLeft".into()), Leader::Chord),
    };
    Leader::Tap(code.into())
}

/// Terse event builders for the tests of this crate.
#[cfg(test)]
pub(crate) mod testkit {
    use super::KeyEv;

    fn guess_code(key: &str) -> String {
        let mut chars = key.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
            (Some(c), None) if c.is_ascii_digit() => format!("Digit{c}"),
            _ => match key {
                " " => "Space",
                "-" => "Minus",
                "=" => "Equal",
                "[" => "BracketLeft",
                "]" => "BracketRight",
                "/" => "Slash",
                "," => "Comma",
                "." => "Period",
                other => other,
            }
            .to_string(),
        }
    }

    /// `mods`: any of "ctrl", "alt", "shift", "meta", "repeat" joined by "+".
    pub fn down(key: &str, mods: &str) -> KeyEv {
        down_code(key, mods, &guess_code(key))
    }

    /// As `down`, on an explicit physical key.
    pub fn down_code(key: &str, mods: &str, code: &str) -> KeyEv {
        let has = |m: &str| mods.split('+').any(|x| x.eq_ignore_ascii_case(m));
        KeyEv {
            key: key.into(),
            code: code.into(),
            shift: has("shift"),
            ctrl: has("ctrl"),
            alt: has("alt"),
            meta: has("meta"),
            repeat: has("repeat"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testkit::{down, down_code};
    use super::*;

    fn norm(text: &str, mac: bool) -> Option<&'static str> {
        // Leaked so assertions can compare against literals tersely.
        normalize_chord(text, mac).map(|s| &*Box::leak(s.into_boxed_str()))
    }

    #[test]
    fn mod_is_cmd_on_macos_and_ctrl_elsewhere() {
        assert_eq!(norm("Mod+T", false), Some("Ctrl+T"));
        assert_eq!(norm("Mod+T", true), Some("Meta+T"));
    }

    #[test]
    fn normalize_is_case_insensitive_and_tolerates_spaces() {
        assert_eq!(norm("mod+j", false), Some("Ctrl+J"));
        assert_eq!(norm("MOD + SHIFT + t", true), Some("Shift+Meta+T"));
        assert_eq!(norm(" ctrl+shift+tab ", false), Some("Ctrl+Shift+Tab"));
    }

    #[test]
    fn modifier_order_is_canonical() {
        assert_eq!(norm("Shift+Ctrl+T", false), Some("Ctrl+Shift+T"));
        assert_eq!(norm("Meta+Shift+Alt+Ctrl+x", false), Some("Ctrl+Alt+Shift+Meta+X"));
        assert_eq!(norm("Ctrl+Ctrl+T", false), Some("Ctrl+T"));
    }

    #[test]
    fn modifier_aliases() {
        assert_eq!(norm("Control+a", false), Some("Ctrl+A"));
        assert_eq!(norm("Option+a", true), Some("Alt+A"));
        assert_eq!(norm("opt+a", true), Some("Alt+A"));
        assert_eq!(norm("Cmd+a", true), Some("Meta+A"));
        assert_eq!(norm("command+a", true), Some("Meta+A"));
        assert_eq!(norm("Super+a", false), Some("Meta+A"));
        assert_eq!(norm("Win+a", false), Some("Meta+A"));
    }

    #[test]
    fn the_plus_key_by_name_or_literally() {
        assert_eq!(norm("Mod+Plus", false), Some("Ctrl+Plus"));
        assert_eq!(norm("Ctrl++", false), Some("Ctrl+Plus"));
        assert_eq!(norm("Ctrl+Shift++", false), Some("Ctrl+Shift+Plus"));
        assert_eq!(norm("+", false), Some("Plus"));
        assert_eq!(norm("mod+plus", true), Some("Meta+Plus"));
    }

    #[test]
    fn symbols_and_digits() {
        assert_eq!(norm("Mod+=", false), Some("Ctrl+="));
        assert_eq!(norm("Mod+-", true), Some("Meta+-"));
        assert_eq!(norm("Mod+[", true), Some("Meta+["));
        assert_eq!(norm("Alt+9", false), Some("Alt+9"));
        assert_eq!(norm("alt+å", false), Some("Alt+Å"));
    }

    #[test]
    fn named_keys_are_canonical_whatever_the_case() {
        assert_eq!(norm("ctrl+space", false), Some("Ctrl+Space"));
        assert_eq!(norm("Ctrl+SPACE", false), Some("Ctrl+Space"));
        assert_eq!(norm("esc", false), Some("Escape"));
        assert_eq!(norm("Esc", false), Some("Escape"));
        assert_eq!(norm("escape", false), Some("Escape"));
        assert_eq!(norm("alt+return", false), Some("Alt+Enter"));
        assert_eq!(norm("alt+arrowleft", false), Some("Alt+Left"));
        assert_eq!(norm("Alt+ArrowLeft", false), Some("Alt+Left"));
        assert_eq!(norm("alt+left", false), Some("Alt+Left"));
        assert_eq!(norm("ctrl+pageup", false), Some("Ctrl+PageUp"));
        assert_eq!(norm("ctrl+PAGEDOWN", false), Some("Ctrl+PageDown"));
        assert_eq!(norm("f5", false), Some("F5"));
        assert_eq!(norm("F12", false), Some("F12"));
        assert_eq!(norm("alt+home", false), Some("Alt+Home"));
    }

    #[test]
    fn a_named_key_in_settings_matches_its_event() {
        let cases = [
            ("ctrl+pageup", down("PageUp", "ctrl")),
            ("alt+arrowleft", down("ArrowLeft", "alt")),
            ("esc", down("Escape", "")),
            ("shift+enter", down("Enter", "shift")),
            ("ctrl+space", down(" ", "ctrl")),
            ("ctrl+delete", down("Delete", "ctrl")),
            ("f5", down("F5", "")),
        ];
        for (text, ev) in cases {
            let chord = normalize_chord(text, false).unwrap();
            assert!(chord_candidates(&ev).contains(&chord), "{text}");
        }
    }

    #[test]
    fn unparseable_chords_are_none() {
        for text in ["", "   ", "Ctrl+", "Hyper+T", "Ctrl+Foo+T", "T+Ctrl", "+T", "Ctrl+ +T"] {
            assert_eq!(normalize_chord(text, false), None, "{text:?}");
        }
    }

    #[test]
    fn odd_names_are_plain_keys_and_never_panic() {
        for name in ["constructor", "__proto__", "toString", "hasOwnProperty", "ß", "🙂", "é́"] {
            assert!(normalize_chord(&format!("Ctrl+{name}"), false).is_some_and(|c| c.starts_with("Ctrl+")));
            assert_eq!(normalize_chord(&format!("{name}+T"), false), None);
        }
        assert_eq!(norm("Ctrl+constructor", false), Some("Ctrl+Constructor"));
    }

    #[test]
    fn letters_are_upper_cased_and_keep_shift() {
        assert_eq!(chord_candidates(&down("t", "ctrl")), ["Ctrl+T"]);
        assert_eq!(chord_candidates(&down("T", "ctrl+shift")), ["Ctrl+Shift+T"]);
        // macOS reports a lower-case key while Cmd is held.
        assert_eq!(chord_candidates(&down("t", "meta+shift")), ["Shift+Meta+T"]);
        // Caps lock does not invent a Shift.
        assert_eq!(chord_candidates(&down("T", "ctrl")), ["Ctrl+T"]);
    }

    #[test]
    fn digits_with_mod_and_behind_symbols() {
        assert_eq!(chord_candidates(&down("1", "ctrl")), ["Ctrl+1"]);
        assert_eq!(chord_candidates(&down("9", "meta")), ["Meta+9"]);
        // macOS: Option+1 types a symbol.
        assert!(chord_candidates(&down_code("¡", "alt", "Digit1")).contains(&"Alt+1".to_string()));
        // AZERTY: digits sit behind Shift, the unshifted row types "&".
        assert_eq!(chord_candidates(&down_code("1", "ctrl+shift", "Digit1")), ["Ctrl+1"]);
        assert_eq!(chord_candidates(&down_code("&", "ctrl", "Digit1")), ["Ctrl+&", "Ctrl+1"]);
    }

    #[test]
    fn plus_equals_and_minus_on_us_and_norwegian_layouts() {
        assert_eq!(chord_candidates(&down_code("+", "ctrl+shift", "Equal")), ["Ctrl+Plus"]);
        assert_eq!(chord_candidates(&down_code("+", "ctrl", "Minus")), ["Ctrl+Plus"]);
        assert_eq!(chord_candidates(&down_code("+", "meta", "Minus")), ["Meta+Plus"]);
        assert_eq!(chord_candidates(&down_code("+", "ctrl", "NumpadAdd")), ["Ctrl+Plus"]);
        assert_eq!(chord_candidates(&down("=", "ctrl")), ["Ctrl+="]);
        assert_eq!(chord_candidates(&down("-", "ctrl")), ["Ctrl+-"]);
        assert_eq!(chord_candidates(&down_code("-", "meta", "Slash")), ["Meta+-"]);
    }

    #[test]
    fn shift_is_not_repeated_for_symbols() {
        assert_eq!(chord_candidates(&down_code("?", "shift", "Slash")), ["?"]);
        assert_eq!(chord_candidates(&down_code("!", "ctrl+shift", "Digit1")), ["Ctrl+!", "Ctrl+Shift+1"]);
    }

    #[test]
    fn space_arrows_and_named_keys() {
        assert_eq!(chord_candidates(&down(" ", "ctrl")), ["Ctrl+Space"]);
        assert_eq!(chord_candidates(&down(" ", "shift")), ["Shift+Space"]);
        assert_eq!(chord_candidates(&down("ArrowLeft", "alt")), ["Alt+Left"]);
        assert_eq!(chord_candidates(&down("Tab", "ctrl+shift")), ["Ctrl+Shift+Tab"]);
        assert_eq!(chord_candidates(&down("F5", "")), ["F5"]);
        assert_eq!(chord_candidates(&down("Home", "alt")), ["Alt+Home"]);
    }

    #[test]
    fn brackets_by_physical_key() {
        assert_eq!(chord_candidates(&down("[", "meta")), ["Meta+["]);
        assert_eq!(chord_candidates(&down_code("å", "meta", "BracketLeft")), ["Meta+Å", "Meta+["]);
        assert_eq!(chord_candidates(&down_code("¨", "meta", "BracketRight")), ["Meta+¨", "Meta+]"]);
    }

    #[test]
    fn modifiers_alone_produce_nothing() {
        for (key, mods, code) in [
            ("Alt", "alt", "AltLeft"),
            ("Shift", "shift", "ShiftLeft"),
            ("Control", "ctrl", "ControlLeft"),
            ("Meta", "meta", "MetaLeft"),
            ("AltGraph", "", "AltRight"),
            ("CapsLock", "", "CapsLock"),
        ] {
            assert!(chord_candidates(&down_code(key, mods, code)).is_empty(), "{key}");
        }
    }

    #[test]
    fn remapped_layouts_are_not_read_by_physical_position() {
        // AZERTY: "a" is physical KeyQ. Ctrl+A must not look like Ctrl+Q (quit).
        assert_eq!(chord_candidates(&down_code("a", "ctrl", "KeyQ")), ["Ctrl+A"]);
        assert_eq!(chord_candidates(&down_code("q", "ctrl", "KeyA")), ["Ctrl+Q"]);
        // QWERTZ: "z" is physical KeyY.
        assert_eq!(chord_candidates(&down_code("z", "ctrl", "KeyY")), ["Ctrl+Z"]);
        // Dvorak: "," is physical KeyW. Ctrl+, must not look like Ctrl+W (close tab).
        assert_eq!(chord_candidates(&down_code(",", "ctrl", "KeyW")), ["Ctrl+,"]);
    }

    #[test]
    fn non_latin_layouts_and_dead_keys_fall_back_to_the_physical_key() {
        assert_eq!(chord_candidates(&down_code("е", "ctrl", "KeyT")), ["Ctrl+Е", "Ctrl+T"]);
        assert_eq!(chord_candidates(&down_code("†", "alt", "KeyT")), ["Alt+†", "Alt+T"]);
        assert_eq!(chord_candidates(&down_code("Dead", "alt", "KeyN")), ["Alt+N"]);
        assert!(chord_candidates(&down_code("Dead", "", "Equal")).is_empty());
    }

    #[test]
    fn altgr_on_windows_is_not_ctrl_or_alt_digit() {
        let c = chord_candidates(&down_code("@", "ctrl+alt", "Digit2"));
        assert_eq!(c, ["Ctrl+Alt+@", "Ctrl+Alt+2"]);
    }

    #[test]
    fn candidates_round_trip_through_normalize() {
        let events = [
            down("t", "ctrl+alt+shift+meta"),
            down("ArrowUp", "shift+meta"),
            down(" ", "ctrl+alt"),
            down_code("+", "ctrl+shift", "Equal"),
            down_code("¡", "alt", "Digit1"),
            down("Escape", ""),
        ];
        for ev in events {
            for c in chord_candidates(&ev) {
                assert_eq!(normalize_chord(&c, false).as_deref(), Some(c.as_str()));
            }
        }
    }

    #[test]
    fn odd_events_never_panic() {
        assert!(chord_candidates(&KeyEv::default()).is_empty());
        assert_eq!(chord_candidates(&down_code("Unidentified", "", "")), ["Unidentified"]);
        for key in ["🙂", "é́", "\u{0}", "ß", "ǆ", "Key", "Digit"] {
            for code in ["", "Key", "KeyÅ", "Keyq", "Digit", "Digit١", "KeyTT", "Digit12", key] {
                let ev = down_code(key, "ctrl+shift", code);
                let _ = chord_candidates(&ev);
                let _ = bare_key(&ev);
            }
        }
        // Only ASCII codes count as physical keys.
        assert_eq!(chord_candidates(&down_code("†", "alt", "Keyt")), ["Alt+†"]);
        assert_eq!(chord_candidates(&down_code("†", "alt", "Digit١")), ["Alt+†"]);
    }

    #[test]
    fn bare_keys() {
        let bare = |ev: KeyEv| bare_key(&ev);
        assert_eq!(bare(down("t", "")).as_deref(), Some("t"));
        assert_eq!(bare(down("T", "shift")).as_deref(), Some("T"));
        assert_eq!(bare(down_code("?", "shift", "Slash")).as_deref(), Some("?"));
        assert_eq!(bare(down("1", "")).as_deref(), Some("1"));
        assert_eq!(bare(down(" ", "")).as_deref(), Some("Space"));
        for name in ["Escape", "Enter", "Backspace", "Tab"] {
            assert_eq!(bare(down(name, "")).as_deref(), Some(name));
        }
        assert_eq!(bare(down("t", "ctrl")), None);
        assert_eq!(bare(down("t", "meta")), None);
        assert_eq!(bare(down("ArrowLeft", "")), None);
        assert_eq!(bare(down("F5", "")), None);
        assert_eq!(bare(down_code("Shift", "shift", "ShiftLeft")), None);
        assert_eq!(bare(down_code("Dead", "", "BracketRight")), None);
        assert_eq!(bare(KeyEv::default()), None);
    }

    #[test]
    fn modifier_keys() {
        for k in ["Shift", "Control", "Alt", "Meta", "AltGraph", "CapsLock", "Fn"] {
            assert!(is_modifier_key(k));
        }
        for k in ["a", "Enter", " ", "Escape", "F1", "", "Dead", "shift"] {
            assert!(!is_modifier_key(k));
        }
    }

    #[test]
    fn display() {
        assert_eq!(display_chord("Ctrl+Shift+T", false), "Ctrl+Shift+T");
        assert_eq!(display_chord("Meta+T", false), "Meta+T");
        assert_eq!(display_chord("Meta+T", true), "Cmd+T");
        assert_eq!(display_chord("Shift+Meta+T", true), "Shift+Cmd+T");
        assert_eq!(display_chord("Alt+1", true), "Opt+1");
        assert_eq!(display_chord("Ctrl+Alt+Shift+Meta+F", true), "Ctrl+Opt+Shift+Cmd+F");
        assert_eq!(display_chord("F5", true), "F5");
    }

    #[test]
    fn leader_setting() {
        let tap = |code: &str| Leader::Tap(code.into());
        assert_eq!(parse_leader("Alt", false), tap("AltLeft"));
        assert_eq!(parse_leader("  aLT ", true), tap("AltLeft"));
        assert_eq!(parse_leader("Control", false), tap("ControlLeft"));
        assert_eq!(parse_leader("ctrl", false), tap("ControlLeft"));
        assert_eq!(parse_leader("SHIFT", false), tap("ShiftLeft"));
        assert_eq!(parse_leader("Meta", true), tap("MetaLeft"));
        assert_eq!(parse_leader("Ctrl+Space", false), Leader::Chord("Ctrl+Space".into()));
        assert_eq!(parse_leader(" control + SPACE ", false), Leader::Chord("Ctrl+Space".into()));
        assert_eq!(parse_leader("Mod+Space", true), Leader::Chord("Meta+Space".into()));
        assert_eq!(parse_leader("Mod+Space", false), Leader::Chord("Ctrl+Space".into()));
        assert_eq!(parse_leader("F1", false), Leader::Chord("F1".into()));
        for bad in ["", "   ", "Hyper+X", "Ctrl+", "Alt+Alt+"] {
            assert_eq!(parse_leader(bad, false), tap("AltLeft"), "{bad:?}");
        }
    }
}
