//! The key state machine. Pure: it is fed the keys page.js consumed and answers
//! what should run.
//!
//! Three layers: direct chords, always available; the leader menu, where plain
//! keys walk a labelled tree; hint mode, where plain keys pick a link label.
//! Detecting the leader and swallowing keys is page.js's job (see PROTOCOL.md).

use std::collections::HashMap;

use crate::keymap::{node_at, Bound, LeaderNode};
use crate::keys::{bare_key, chord_candidates, is_modifier_key, KeyEv};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Normal,
    Leader,
    Hint,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub run: Option<Bound>,
    /// Mode or pending sequence changed; the UI needs a refresh.
    pub changed: bool,
    /// A key for the page's link-label overlay.
    pub hint_key: Option<String>,
}

impl Outcome {
    fn changed() -> Self {
        Outcome { changed: true, ..Default::default() }
    }

    fn run(command: &'static str, arg: Option<u32>, changed: bool) -> Self {
        Outcome { run: Some(Bound { command, arg }), changed, hint_key: None }
    }
}

pub struct KeyEngine {
    pub mode: Mode,
    /// Keys pressed so far in the leader sequence.
    pub path: Vec<String>,
    chords: HashMap<String, Bound>,
    tree: LeaderNode,
}

impl KeyEngine {
    pub fn new(chords: HashMap<String, Bound>, tree: LeaderNode) -> Self {
        KeyEngine { mode: Mode::Normal, path: Vec::new(), chords, tree }
    }

    /// The tree node the pending sequence points at (the root if it is invalid).
    pub fn node(&self) -> &LeaderNode {
        node_at(&self.tree, &self.path).unwrap_or(&self.tree)
    }

    /// Back to normal mode. Returns true when anything changed.
    pub fn reset(&mut self) -> bool {
        let changed = self.mode != Mode::Normal || !self.path.is_empty();
        self.mode = Mode::Normal;
        self.path.clear();
        changed
    }

    pub fn enter_hint(&mut self) {
        self.mode = Mode::Hint;
        self.path.clear();
    }

    /// The leader was pressed. `text`: a text box of the browser's own UI has
    /// focus, so the leader only closes it.
    pub fn leader(&mut self, text: bool) -> Outcome {
        if text {
            return Outcome::run("overlay.close", None, false);
        }
        match self.mode {
            Mode::Hint => {
                self.reset();
                Outcome::run("hint.stop", None, true)
            }
            Mode::Leader => {
                self.reset();
                Outcome::changed()
            }
            Mode::Normal => {
                self.mode = Mode::Leader;
                self.path.clear();
                Outcome::changed()
            }
        }
    }

    /// A key-down that page.js consumed. `text` as for `leader`; plain keys
    /// never arrive in that case, so it changes nothing here.
    pub fn key(&mut self, ev: &KeyEv, _text: bool) -> Outcome {
        if is_modifier_key(&ev.key) {
            return Outcome::default();
        }
        let mut changed = false;
        match self.mode {
            Mode::Hint => return self.hint_key(ev),
            // A chord with Ctrl/Cmd leaves the menu and is handled as a chord.
            Mode::Leader if ev.ctrl || ev.meta => changed = self.reset(),
            Mode::Leader => return self.leader_key(ev),
            Mode::Normal => {}
        }
        match chord_candidates(ev).iter().find_map(|c| self.chords.get(c)) {
            Some(bound) => Outcome { run: Some(bound.clone()), changed, hint_key: None },
            None => Outcome { changed, ..Default::default() },
        }
    }

    fn hint_key(&mut self, ev: &KeyEv) -> Outcome {
        if ev.key == "Escape" {
            self.reset();
            return Outcome::run("hint.stop", None, true);
        }
        if ev.ctrl || ev.meta || ev.alt {
            return Outcome::default();
        }
        let hint_key = bare_key(ev).filter(|k| k == "Backspace" || k.chars().count() == 1);
        Outcome { hint_key, ..Default::default() }
    }

    fn leader_key(&mut self, ev: &KeyEv) -> Outcome {
        // Arrows, function keys, dead keys: ignored.
        let Some(k) = bare_key(ev) else { return Outcome::default() };
        match k.as_str() {
            "Escape" => {
                self.reset();
                return Outcome::changed();
            }
            "Backspace" => {
                if self.path.pop().is_none() {
                    self.reset();
                }
                return Outcome::changed();
            }
            _ => {}
        }
        let next = node_at(self.node(), std::slice::from_ref(&k));
        let group = next.is_some_and(|n| !n.children.is_empty());
        let target = next.and_then(|n| n.command.map(|c| (c, n.arg, n.sticky))).filter(|_| !group);
        // Auto-repeat only repeats a sticky command; a held group, non-sticky
        // command or unknown key does nothing.
        if ev.repeat && !target.is_some_and(|(_, _, sticky)| sticky) {
            return Outcome::default();
        }
        if group {
            self.path.push(k);
            return Outcome::changed();
        }
        match target {
            Some((command, arg, sticky)) => {
                if !sticky {
                    self.reset();
                }
                Outcome::run(command, arg, true)
            }
            // Unknown key: close the menu.
            None => {
                self.reset();
                Outcome::changed()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::{build_chords, build_tree, command_id};
    use crate::keys::testkit::{down, down_code};
    use std::collections::BTreeMap;

    type Overrides<'a> = &'a [(&'a str, Option<&'a str>)];

    fn map(entries: Overrides) -> BTreeMap<String, Option<String>> {
        entries.iter().map(|(k, v)| (k.to_string(), v.map(str::to_string))).collect()
    }

    fn engine_with(mac: bool, keys: Overrides, leader_keys: Overrides) -> KeyEngine {
        KeyEngine::new(build_chords(&map(keys), mac), build_tree(&map(leader_keys)))
    }

    fn engine() -> KeyEngine {
        engine_with(false, &[], &[])
    }

    /// An engine with the leader menu open.
    fn menu() -> KeyEngine {
        let mut e = engine();
        e.leader(false);
        assert_eq!(e.mode, Mode::Leader);
        e
    }

    fn hints() -> KeyEngine {
        let mut e = engine();
        e.enter_hint();
        assert_eq!(e.mode, Mode::Hint);
        e
    }

    fn press(e: &mut KeyEngine, key: &str, mods: &str) -> Outcome {
        e.key(&down(key, mods), false)
    }

    fn ran(command: &'static str, arg: Option<u32>, changed: bool) -> Outcome {
        assert!(command_id(command).is_some());
        Outcome { run: Some(Bound { command, arg }), changed, hint_key: None }
    }

    fn changed() -> Outcome {
        Outcome { changed: true, ..Default::default() }
    }

    fn nothing() -> Outcome {
        Outcome::default()
    }

    #[test]
    fn leader_opens_and_closes_the_menu() {
        let mut e = engine();
        assert_eq!(e.leader(false), changed());
        assert_eq!((e.mode, e.path.len()), (Mode::Leader, 0));
        press(&mut e, "s", "");
        assert_eq!(e.leader(false), changed());
        assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
    }

    #[test]
    fn leader_with_a_text_box_focused_closes_the_overlay() {
        let mut e = engine();
        assert_eq!(e.leader(true), ran("overlay.close", None, false));
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn leader_leaves_hint_mode() {
        let mut e = hints();
        assert_eq!(e.leader(false), ran("hint.stop", None, true));
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn a_command_key_runs_and_closes_the_menu() {
        let mut e = menu();
        assert_eq!(press(&mut e, "t", ""), ran("tab.new", None, true));
        assert_eq!(e.mode, Mode::Normal);
        let mut e = menu();
        assert_eq!(press(&mut e, "3", ""), ran("space.go", Some(3), true));
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn a_group_key_descends() {
        let mut e = menu();
        assert_eq!(press(&mut e, "s", ""), changed());
        assert_eq!((e.mode, e.path.as_slice()), (Mode::Leader, &["s".to_string()][..]));
        assert_eq!(e.node().label, "space");
        press(&mut e, "m", "");
        assert_eq!(e.path, ["s", "m"]);
        assert_eq!(press(&mut e, "4", ""), ran("tab.toSpace", Some(4), true));
        assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
    }

    #[test]
    fn shift_alone_keeps_the_menu_open_so_capitals_can_be_typed() {
        let mut e = menu();
        assert_eq!(e.key(&down_code("Shift", "shift", "ShiftLeft"), false), nothing());
        assert_eq!(e.mode, Mode::Leader);
        assert_eq!(press(&mut e, "T", "shift"), changed());
        assert_eq!(e.path, ["T"]);
        assert_eq!(press(&mut e, "p", ""), ran("tab.pin", None, true));
        // Shifted symbols inside a group.
        let mut e = menu();
        press(&mut e, "T", "shift");
        assert_eq!(e.key(&down_code(">", "shift", "Period"), false), ran("tab.moveRight", None, true));
        assert_eq!(e.mode, Mode::Leader);
    }

    #[test]
    fn case_is_significant() {
        assert_eq!(press(&mut menu(), "f", ""), ran("hint.open", None, true));
        assert_eq!(press(&mut menu(), "F", "shift"), ran("hint.newtab", None, true));
    }

    #[test]
    fn a_sticky_command_keeps_the_menu_open_at_the_same_level() {
        let mut e = menu();
        for _ in 0..3 {
            assert_eq!(press(&mut e, "j", ""), ran("tab.next", None, true));
            assert_eq!((e.mode, e.path.len()), (Mode::Leader, 0));
        }
        assert_eq!(press(&mut e, "k", ""), ran("tab.prev", None, true));
        assert_eq!(press(&mut e, "t", ""), ran("tab.new", None, true));
        assert_eq!(e.mode, Mode::Normal);

        let mut e = menu();
        press(&mut e, "v", "");
        assert_eq!(e.key(&down_code("+", "shift", "Equal"), false), ran("view.zoomIn", None, true));
        assert_eq!(e.key(&down_code("+", "", "Minus"), false), ran("view.zoomIn", None, true));
        assert_eq!(press(&mut e, "-", ""), ran("view.zoomOut", None, true));
        assert_eq!(e.path, ["v"]);
        assert_eq!(press(&mut e, "0", ""), ran("view.zoomReset", None, true));
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn auto_repeat_only_repeats_sticky_commands() {
        let mut e = menu();
        press(&mut e, "j", "");
        for _ in 0..5 {
            assert_eq!(press(&mut e, "j", "repeat"), ran("tab.next", None, true));
        }
        assert_eq!(e.mode, Mode::Leader);
        // A held non-sticky command never runs from a repeat.
        assert_eq!(press(&mut e, "x", "repeat"), nothing());
        assert_eq!(press(&mut e, "3", "repeat"), nothing());
        assert_eq!(e.mode, Mode::Leader);
        // A held group key neither descends twice nor closes the menu.
        press(&mut e, "s", "");
        for _ in 0..5 {
            assert_eq!(press(&mut e, "s", "repeat"), nothing());
        }
        assert_eq!((e.mode, e.path.as_slice()), (Mode::Leader, &["s".to_string()][..]));
        // A held unknown key does not close it either.
        assert_eq!(press(&mut e, "z", "repeat"), nothing());
        assert_eq!(e.mode, Mode::Leader);
    }

    #[test]
    fn a_non_sticky_command_runs_once_when_held() {
        let mut e = menu();
        assert_eq!(press(&mut e, "x", ""), ran("tab.close", None, true));
        // page.js keeps reporting the repeats; in normal mode a bare "x" is unbound.
        for _ in 0..5 {
            assert_eq!(press(&mut e, "x", "repeat"), nothing());
        }
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn an_unknown_key_closes_the_menu() {
        let mut e = menu();
        assert_eq!(press(&mut e, "Z", "shift"), changed());
        assert_eq!(e.mode, Mode::Normal);
        let mut e = menu();
        press(&mut e, "s", "");
        assert_eq!(press(&mut e, "z", ""), changed());
        assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
        for k in [" ", "Enter", "Tab", "é", "🙂"] {
            let mut e = menu();
            assert_eq!(press(&mut e, k, ""), changed(), "{k:?}");
            assert_eq!(e.mode, Mode::Normal);
        }
    }

    #[test]
    fn odd_key_names_are_unknown_or_ignored_never_a_panic() {
        for k in ["constructor", "__proto__", "toString", "hasOwnProperty", "valueOf", "", "Unidentified", "Process"] {
            for mode in [Mode::Normal, Mode::Leader, Mode::Hint] {
                let mut e = engine();
                e.mode = mode;
                let out = e.key(&down_code(k, "", k), false);
                assert_eq!(out, nothing(), "{k:?} in {mode:?}");
                assert_eq!(e.mode, mode);
            }
        }
    }

    #[test]
    fn escape_closes_from_any_depth() {
        let mut e = menu();
        press(&mut e, "s", "");
        press(&mut e, "m", "");
        assert_eq!(press(&mut e, "Escape", ""), changed());
        assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
    }

    #[test]
    fn backspace_goes_up_one_level_and_closes_at_the_top() {
        let mut e = menu();
        press(&mut e, "s", "");
        press(&mut e, "m", "");
        assert_eq!(press(&mut e, "Backspace", ""), changed());
        assert_eq!((e.mode, e.path.as_slice()), (Mode::Leader, &["s".to_string()][..]));
        press(&mut e, "Backspace", "");
        assert_eq!((e.mode, e.path.len()), (Mode::Leader, 0));
        assert_eq!(press(&mut e, "Backspace", ""), changed());
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn arrows_function_and_dead_keys_are_ignored_in_the_menu() {
        let mut e = menu();
        press(&mut e, "s", "");
        for k in ["ArrowDown", "ArrowLeft", "F5", "PageDown", "Home", "Dead"] {
            assert_eq!(press(&mut e, k, ""), nothing(), "{k}");
        }
        assert_eq!(press(&mut e, "ArrowLeft", "alt"), nothing());
        assert_eq!((e.mode, e.path.as_slice()), (Mode::Leader, &["s".to_string()][..]));
    }

    #[test]
    fn a_mod_chord_closes_the_menu_and_still_runs() {
        for mac in [false, true] {
            let m = if mac { "meta" } else { "ctrl" };
            let mut e = engine_with(mac, &[], &[]);
            e.leader(false);
            press(&mut e, "s", "");
            let modifier = if mac { down_code("Meta", m, "MetaLeft") } else { down_code("Control", m, "ControlLeft") };
            assert_eq!(e.key(&modifier, false), nothing());
            assert_eq!(e.mode, Mode::Leader);
            assert_eq!(press(&mut e, "t", m), ran("tab.new", None, true));
            assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
            // An unbound one (copy) closes the menu and runs nothing.
            e.leader(false);
            assert_eq!(press(&mut e, "c", m), changed());
            assert_eq!(e.mode, Mode::Normal);
        }
    }

    #[test]
    fn leader_overrides_are_honoured() {
        let mut e = engine_with(false, &[], &[("T p", None), ("g h", Some("nav.home")), ("x", Some("tab.pin"))]);
        e.leader(false);
        assert_eq!(press(&mut e, "x", ""), ran("tab.pin", None, true));
        e.leader(false);
        press(&mut e, "g", "");
        assert_eq!(e.path, ["g"]);
        assert_eq!(press(&mut e, "h", ""), ran("nav.home", None, true));
        e.leader(false);
        press(&mut e, "T", "shift");
        assert_eq!(press(&mut e, "p", ""), changed());
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn reset_and_node() {
        let mut e = engine();
        assert_eq!(e.node().label, "keys");
        assert!(!e.reset());
        e.leader(false);
        press(&mut e, "s", "");
        assert!(e.reset());
        assert_eq!((e.mode, e.path.len()), (Mode::Normal, 0));
        assert!(!e.reset());
        // A path set from outside that does not exist falls back to the root.
        e.path = vec!["nope".into(), "__proto__".into()];
        assert_eq!(e.node().label, "keys");
        assert!(e.reset());
    }

    #[test]
    fn normal_mode_chords() {
        for mac in [false, true] {
            let m = if mac { "meta" } else { "ctrl" };
            let mut e = engine_with(mac, &[], &[]);
            assert_eq!(press(&mut e, "t", m), ran("tab.new", None, false));
            assert_eq!(press(&mut e, "t", &format!("{m}+shift")), ran("tab.reopen", None, false));
            assert_eq!(press(&mut e, "5", m), ran("tab.go", Some(5), false));
            assert_eq!(press(&mut e, "3", if mac { "ctrl" } else { "alt" }), ran("space.go", Some(3), false));
            assert_eq!(e.key(&down_code("+", m, "Minus"), false), ran("view.zoomIn", None, false));
            assert_eq!(e.key(&down_code("-", m, "Slash"), false), ran("view.zoomOut", None, false));
            // Repeats of a chord are allowed.
            assert_eq!(press(&mut e, "Tab", "ctrl+repeat"), ran("tab.next", None, false));
            // Unbound chords, plain keys and modifiers do nothing.
            for (k, mods) in [("c", m), ("a", m), ("a", ""), ("t", ""), (" ", ""), ("Enter", ""), ("Escape", "")] {
                assert_eq!(press(&mut e, k, mods), nothing(), "{mods}+{k}");
            }
            assert_eq!(e.key(&down_code("a", m, "KeyQ"), false), nothing());
            assert_eq!(e.key(&down_code("Alt", "alt", "AltLeft"), false), nothing());
            // With a text box focused nothing differs.
            assert_eq!(e.key(&down("t", m), true), ran("tab.new", None, false));
            assert_eq!(e.mode, Mode::Normal);
        }
    }

    #[test]
    fn chord_overrides_and_dead_keys() {
        let mut e = engine_with(true, &[("mod+j", Some("tab.next")), ("Mod+T", None), ("Alt+N", Some("tab.prev"))], &[]);
        assert_eq!(press(&mut e, "j", "meta"), ran("tab.next", None, false));
        assert_eq!(press(&mut e, "t", "meta"), nothing());
        // Option+N is a dead key on macOS; the physical key still matches.
        assert_eq!(e.key(&down_code("Dead", "alt", "KeyN"), false), ran("tab.prev", None, false));
        assert_eq!(e.key(&down_code("Dead", "alt", "KeyE"), false), nothing());
    }

    #[test]
    fn hint_keys() {
        let mut e = hints();
        let hint = |k: &str| Outcome { hint_key: Some(k.into()), ..Default::default() };
        assert_eq!(press(&mut e, "a", ""), hint("a"));
        assert_eq!(press(&mut e, "S", "shift"), hint("S"));
        assert_eq!(press(&mut e, "7", ""), hint("7"));
        assert_eq!(press(&mut e, ";", ""), hint(";"));
        assert_eq!(press(&mut e, "a", "repeat"), hint("a"));
        assert_eq!(press(&mut e, "Backspace", ""), hint("Backspace"));
        assert_eq!(e.mode, Mode::Hint);
    }

    #[test]
    fn hint_mode_ignores_everything_else() {
        let mut e = hints();
        for (k, mods) in [
            ("Enter", ""),
            ("Tab", ""),
            (" ", ""),
            ("ArrowDown", ""),
            ("F5", ""),
            ("Dead", ""),
            ("t", "ctrl"),
            ("w", "meta"),
            ("q", "ctrl"),
            ("1", "alt"),
            ("a", "alt"),
            ("ArrowLeft", "alt"),
            ("Backspace", "ctrl"),
        ] {
            assert_eq!(press(&mut e, k, mods), nothing(), "{mods}+{k}");
            assert_eq!(e.mode, Mode::Hint);
        }
        assert_eq!(e.key(&down_code("Shift", "shift", "ShiftLeft"), false), nothing());
    }

    #[test]
    fn escape_stops_hints() {
        let mut e = hints();
        assert_eq!(press(&mut e, "Escape", ""), ran("hint.stop", None, true));
        assert_eq!(e.mode, Mode::Normal);
        assert_eq!(press(&mut e, "a", ""), nothing());
    }

    #[test]
    fn hint_mode_from_the_menu() {
        let mut e = menu();
        press(&mut e, "s", "");
        e.enter_hint();
        assert_eq!((e.mode, e.path.len()), (Mode::Hint, 0));

        // The f command followed by enter_hint, as the host does it.
        let mut e = menu();
        assert_eq!(press(&mut e, "f", ""), ran("hint.open", None, true));
        e.enter_hint();
        assert_eq!(press(&mut e, "a", "").hint_key.as_deref(), Some("a"));
        assert_eq!(press(&mut e, "Escape", ""), ran("hint.stop", None, true));
        assert_eq!(e.mode, Mode::Normal);
    }

    #[test]
    fn a_hand_built_tree_with_an_empty_node_is_a_dead_key_not_a_panic() {
        let tree = LeaderNode {
            label: "keys".into(),
            children: vec![("a".into(), LeaderNode { label: "empty".into(), ..Default::default() })],
            ..Default::default()
        };
        let mut e = KeyEngine::new(HashMap::new(), tree);
        e.leader(false);
        assert_eq!(press(&mut e, "a", ""), changed());
        assert_eq!(e.mode, Mode::Normal);
    }
}
