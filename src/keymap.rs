//! Commands and the default key bindings. Pure data plus merge helpers.

use std::collections::{BTreeMap, HashMap};

use crate::keys::{display_chord, normalize_chord};

/// Every command, with the label shown in the which-key panel and palette.
pub const COMMANDS: &[(&str, &str)] = &[
    ("tab.new", "new tab"),
    ("tab.close", "close tab"),
    ("tab.reopen", "reopen closed tab"),
    ("tab.next", "next tab"),
    ("tab.prev", "previous tab"),
    ("tab.go", "go to tab"),
    ("tab.duplicate", "duplicate tab"),
    ("tab.pin", "pin / unpin tab"),
    ("tab.closeOthers", "close other tabs"),
    ("tab.moveLeft", "move tab left"),
    ("tab.moveRight", "move tab right"),
    ("tab.toSpace", "move tab to space"),
    ("nav.back", "back"),
    ("nav.forward", "forward"),
    ("nav.reload", "reload"),
    ("nav.hardReload", "reload without cache"),
    ("nav.stop", "stop loading"),
    ("nav.home", "home page"),
    ("palette.open", "open URL or search"),
    ("palette.edit", "edit current URL"),
    ("palette.tabs", "switch tab"),
    ("palette.commands", "all commands"),
    ("palette.bookmarks", "bookmarks"),
    ("palette.history", "history"),
    ("find.open", "find in page"),
    ("hint.open", "follow link"),
    ("hint.newtab", "link in new tab"),
    ("hint.stop", "cancel link labels"),
    ("overlay.close", "close overlay"),
    ("space.go", "go to space"),
    ("space.next", "next space"),
    ("space.prev", "previous space"),
    ("space.rename", "rename space"),
    ("space.color", "space colour"),
    ("space.clear", "sign this space out"),
    ("history.clear", "clear history"),
    ("view.zoomIn", "zoom in"),
    ("view.zoomOut", "zoom out"),
    ("view.zoomReset", "reset zoom"),
    ("view.fullscreen", "fullscreen"),
    ("view.bar", "move / hide bar"),
    ("view.devtools", "developer tools"),
    ("page.print", "print"),
    ("url.copy", "copy URL"),
    ("url.paste", "paste and go"),
    ("bookmark.toggle", "toggle bookmark"),
    ("settings.labels", "toggle key labels"),
    ("settings.edit", "open settings file"),
    ("settings.reload", "reload settings"),
    ("app.quit", "quit"),
];

fn command(id: &str) -> Option<&'static (&'static str, &'static str)> {
    COMMANDS.iter().find(|(c, _)| *c == id)
}

/// The interned id, if `id` is a command.
pub fn command_id(id: &str) -> Option<&'static str> {
    command(id).map(|(id, _)| *id)
}

pub fn command_label(id: &str) -> Option<&'static str> {
    command(id).map(|(_, label)| *label)
}

/// Commands that need an argument or make no sense in the command palette.
pub fn is_hidden_command(id: &str) -> bool {
    matches!(id, "tab.go" | "tab.toSpace" | "space.go" | "hint.stop" | "overlay.close")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bound {
    pub command: &'static str,
    pub arg: Option<u32>,
}

/// A node of the leader tree: a group (has children) or a command.
#[derive(Clone, Debug, Default)]
pub struct LeaderNode {
    pub label: String,
    pub command: Option<&'static str>,
    pub arg: Option<u32>,
    pub sticky: bool,
    /// Not listed in the which-key panel (digits 2-9 of a range).
    pub hidden: bool,
    /// Key text to show instead of the real key ("1-9").
    pub display: Option<String>,
    /// Insertion order is display order.
    pub children: Vec<(String, LeaderNode)>,
}

impl LeaderNode {
    fn child(&self, key: &str) -> Option<&LeaderNode> {
        self.children.iter().find(|(k, _)| k == key).map(|(_, n)| n)
    }
}

/// Parse "space.go:2" into a binding.
pub fn parse_binding(text: &str) -> Option<Bound> {
    let mut parts = text.split(':').map(str::trim);
    let command = command_id(parts.next()?)?;
    let arg = match parts.next() {
        None => None,
        // Digits only: no sign, exponent or radix prefix.
        Some(raw) if !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()) => Some(raw.parse().ok()?),
        Some(_) => return None,
    };
    parts.next().is_none().then_some(Bound { command, arg })
}

fn default_chords(mac: bool) -> Vec<(String, &'static str, Option<u32>)> {
    let mut list: Vec<(String, &'static str, Option<u32>)> = [
        ("Mod+T", "tab.new"),
        ("Mod+W", "tab.close"),
        ("Mod+Shift+T", "tab.reopen"),
        ("Ctrl+Tab", "tab.next"),
        ("Ctrl+Shift+Tab", "tab.prev"),
        ("Mod+L", "palette.edit"),
        ("Mod+K", "palette.open"),
        ("Mod+Shift+A", "palette.tabs"),
        ("Mod+Shift+P", "palette.commands"),
        ("Mod+Shift+B", "palette.bookmarks"),
        ("Mod+Shift+H", "palette.history"),
        ("Mod+F", "find.open"),
        ("Mod+R", "nav.reload"),
        ("F5", "nav.reload"),
        ("Mod+Shift+R", "nav.hardReload"),
        ("Alt+Home", "nav.home"),
        ("Mod+Plus", "view.zoomIn"),
        ("Mod+=", "view.zoomIn"),
        ("Mod+-", "view.zoomOut"),
        ("Mod+0", "view.zoomReset"),
        ("F12", "view.devtools"),
        ("Mod+P", "page.print"),
        ("Mod+D", "bookmark.toggle"),
        ("Mod+Shift+C", "url.copy"),
        ("Mod+Shift+V", "url.paste"),
        ("Mod+Q", "app.quit"),
    ]
    .into_iter()
    .chain(if mac {
        [("Mod+[", "nav.back"), ("Mod+]", "nav.forward"), ("Ctrl+Meta+F", "view.fullscreen")]
    } else {
        [("Alt+Left", "nav.back"), ("Alt+Right", "nav.forward"), ("F11", "view.fullscreen")]
    })
    .map(|(chord, command)| (chord.to_string(), command, None))
    .collect();
    // On macOS Option+digit types characters ("|", "[", "]" on Nordic layouts),
    // so spaces use Ctrl there.
    let space_mod = if mac { "Ctrl" } else { "Alt" };
    for d in 1..=9 {
        list.push((format!("Mod+{d}"), "tab.go", Some(d)));
        list.push((format!("{space_mod}+{d}"), "space.go", Some(d)));
    }
    list
}

/// Direct chords, after applying the user's overrides (`None` unbinds).
/// Keys are canonical chords.
pub fn build_chords(keys: &BTreeMap<String, Option<String>>, mac: bool) -> HashMap<String, Bound> {
    let mut map = HashMap::new();
    for (chord, command, arg) in default_chords(mac) {
        if let Some(c) = normalize_chord(&chord, mac) {
            map.insert(c, Bound { command, arg });
        }
    }
    for (chord, target) in keys {
        let Some(c) = normalize_chord(chord, mac) else { continue };
        match target {
            None => {
                map.remove(&c);
            }
            Some(text) => {
                if let Some(bound) = parse_binding(text) {
                    map.insert(c, bound);
                }
            }
        }
    }
    map
}

fn leaf(key: &str, command: &'static str) -> (String, LeaderNode) {
    let label = command_label(command).unwrap_or(command).to_string();
    (key.to_string(), LeaderNode { label, command: Some(command), ..Default::default() })
}

fn sticky(key: &str, command: &'static str) -> (String, LeaderNode) {
    let (key, node) = leaf(key, command);
    (key, LeaderNode { sticky: true, ..node })
}

fn group(key: &str, label: &str, children: Vec<(String, LeaderNode)>) -> (String, LeaderNode) {
    (key.to_string(), LeaderNode { label: label.to_string(), children, ..Default::default() })
}

fn digit_range(command: &'static str, label: &'static str) -> impl Iterator<Item = (String, LeaderNode)> {
    (1..=9).map(move |d| {
        let node = LeaderNode {
            label: label.to_string(),
            command: Some(command),
            arg: Some(d),
            hidden: d != 1,
            display: Some("1-9".into()),
            ..Default::default()
        };
        (d.to_string(), node)
    })
}

fn default_tree() -> LeaderNode {
    let mut children = vec![
        leaf("o", "palette.open"),
        leaf("e", "palette.edit"),
        leaf("t", "tab.new"),
        leaf("x", "tab.close"),
        leaf("u", "tab.reopen"),
        sticky("j", "tab.next"),
        sticky("k", "tab.prev"),
        sticky("h", "nav.back"),
        sticky("l", "nav.forward"),
        leaf("r", "nav.reload"),
        leaf("f", "hint.open"),
        leaf("F", "hint.newtab"),
        leaf("b", "palette.tabs"),
        leaf("/", "find.open"),
        leaf(":", "palette.commands"),
        leaf("y", "url.copy"),
        leaf("p", "url.paste"),
        leaf("m", "bookmark.toggle"),
        leaf("M", "palette.bookmarks"),
        leaf("H", "palette.history"),
        group(
            "T",
            "tab",
            vec![
                leaf("p", "tab.pin"),
                leaf("d", "tab.duplicate"),
                leaf("o", "tab.closeOthers"),
                sticky("<", "tab.moveLeft"),
                sticky(">", "tab.moveRight"),
            ],
        ),
        group(
            "s",
            "space",
            vec![
                sticky("n", "space.next"),
                sticky("p", "space.prev"),
                leaf("r", "space.rename"),
                sticky("c", "space.color"),
                group("m", "move tab to space", digit_range("tab.toSpace", "move tab to space").collect()),
            ],
        ),
        group(
            "v",
            "view",
            vec![
                sticky("+", "view.zoomIn"),
                sticky("-", "view.zoomOut"),
                leaf("0", "view.zoomReset"),
                leaf("f", "view.fullscreen"),
                sticky("b", "view.bar"),
                leaf("d", "view.devtools"),
                leaf("p", "page.print"),
            ],
        ),
        group(
            ",",
            "settings",
            vec![leaf("l", "settings.labels"), leaf("e", "settings.edit"), leaf("r", "settings.reload")],
        ),
        leaf("q", "app.quit"),
    ];
    children.extend(digit_range("space.go", "go to space"));
    LeaderNode { label: "keys".into(), children, ..Default::default() }
}

/// A key the engine can deliver inside the leader menu: one character or a
/// named key. Escape and Backspace are taken by the menu itself.
fn is_leader_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!((chars.next(), chars.next()), (Some(_), None)) || matches!(key, "Space" | "Enter" | "Tab")
}

/// Bind (`Some`) or unbind (`None`) the command at `path` below `node`.
fn apply(node: &mut LeaderNode, path: &[&str], bound: Option<&Bound>) {
    let Some((&key, rest)) = path.split_first() else { return };
    let pos = node.children.iter().position(|(k, _)| k == key);
    if rest.is_empty() {
        match (bound, pos) {
            (None, Some(i)) => {
                node.children.remove(i);
            }
            (None, None) => {}
            (Some(b), _) => {
                let label = command_label(b.command).unwrap_or(b.command);
                let label = b.arg.map_or_else(|| label.to_string(), |n| format!("{label} {n}"));
                let leaf = LeaderNode { label, command: Some(b.command), arg: b.arg, ..Default::default() };
                match pos {
                    Some(i) => node.children[i].1 = leaf,
                    None => node.children.push((key.to_string(), leaf)),
                }
            }
        }
        return;
    }
    match pos {
        Some(i) => {
            let child = &mut node.children[i].1;
            // A command is already bound on the way; it must be unbound first.
            if child.command.is_some() {
                return;
            }
            apply(child, rest, bound);
            // An emptied group would be a dead end in the menu.
            if child.children.is_empty() {
                node.children.remove(i);
            }
        }
        // Unbinding something that does not exist creates nothing.
        None if bound.is_some() => {
            let (key, mut child) = group(key, key, Vec::new());
            apply(&mut child, rest, bound);
            node.children.push((key, child));
        }
        None => {}
    }
}

/// The leader tree, after applying the user's `"T p": "command"` overrides
/// (`None` unbinds). Invalid entries are ignored.
pub fn build_tree(leader_keys: &BTreeMap<String, Option<String>>) -> LeaderNode {
    let mut root = default_tree();
    for (path, target) in leader_keys {
        let keys: Vec<&str> = path.split_whitespace().collect();
        if keys.is_empty() || !keys.iter().all(|k| is_leader_key(k)) {
            continue;
        }
        match target {
            None => apply(&mut root, &keys, None),
            Some(text) => {
                if let Some(bound) = parse_binding(text) {
                    apply(&mut root, &keys, Some(&bound));
                }
            }
        }
    }
    root
}

/// Walk the tree along a key path. `None` when the path does not exist.
pub fn node_at<'a>(root: &'a LeaderNode, path: &[String]) -> Option<&'a LeaderNode> {
    path.iter().try_fold(root, |node, key| node.child(key))
}

/// One entry in the which-key panel.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct WhichItem {
    pub key: String,
    pub label: String,
    /// Opens a further level instead of running a command.
    pub group: bool,
    /// The menu stays open after this key, so it can be repeated.
    pub sticky: bool,
}

/// The entries to list in the which-key panel for a node.
pub fn which_items(node: &LeaderNode) -> Vec<WhichItem> {
    node.children
        .iter()
        .filter(|(_, child)| !child.hidden)
        .map(|(key, child)| WhichItem {
            key: child.display.clone().unwrap_or_else(|| key.clone()),
            label: child.label.clone(),
            group: !child.children.is_empty(),
            sticky: child.sticky,
        })
        .collect()
}

/// command id -> the shortcuts that reach it, for the command palette: leader
/// sequences in menu order, then chords (as displayed on this platform) sorted.
pub fn shortcut_index(
    chords: &HashMap<String, Bound>,
    tree: &LeaderNode,
    leader_label: &str,
    mac: bool,
) -> HashMap<String, Vec<String>> {
    fn walk(node: &LeaderNode, prefix: &str, index: &mut HashMap<String, Vec<String>>) {
        for (key, child) in node.children.iter().filter(|(_, c)| !c.hidden) {
            let text = format!("{prefix} {}", child.display.as_deref().unwrap_or(key));
            if !child.children.is_empty() {
                walk(child, &text, index);
            } else if let Some(command) = child.command {
                let list = index.entry(command.to_string()).or_default();
                if !list.contains(&text) {
                    list.push(text);
                }
            }
        }
    }
    let mut index = HashMap::new();
    walk(tree, leader_label, &mut index);
    let mut direct: Vec<(&'static str, String)> = chords
        .iter()
        .filter(|(_, bound)| bound.arg.is_none())
        .map(|(chord, bound)| (bound.command, display_chord(chord, mac)))
        .collect();
    direct.sort();
    for (command, text) in direct {
        index.entry(command.to_string()).or_default().push(text);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::testkit::{down, down_code};
    use crate::keys::{chord_candidates, KeyEv};

    fn overrides(entries: &[(&str, Option<&str>)]) -> BTreeMap<String, Option<String>> {
        entries.iter().map(|(k, v)| (k.to_string(), v.map(str::to_string))).collect()
    }

    fn chords(entries: &[(&str, Option<&str>)], mac: bool) -> HashMap<String, Bound> {
        build_chords(&overrides(entries), mac)
    }

    fn tree(entries: &[(&str, Option<&str>)]) -> LeaderNode {
        build_tree(&overrides(entries))
    }

    fn at<'a>(root: &'a LeaderNode, path: &[&str]) -> Option<&'a LeaderNode> {
        node_at(root, &path.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    fn cmd<'a>(root: &'a LeaderNode, path: &[&str]) -> Option<&'a str> {
        at(root, path).and_then(|n| n.command)
    }

    /// What an event runs through the direct chords, the way the engine looks it up.
    fn hit(map: &HashMap<String, Bound>, ev: KeyEv) -> Option<(&'static str, Option<u32>)> {
        chord_candidates(&ev).iter().find_map(|c| map.get(c)).map(|b| (b.command, b.arg))
    }

    /// Structural snapshot, since LeaderNode has no PartialEq.
    fn dump(node: &LeaderNode) -> String {
        format!("{node:?}")
    }

    fn mod_key(mac: bool) -> &'static str {
        if mac {
            "meta"
        } else {
            "ctrl"
        }
    }

    #[test]
    fn commands_table() {
        assert_eq!(command_id("tab.new"), Some("tab.new"));
        assert_eq!(command_label("tab.new"), Some("new tab"));
        for id in ["tab.nope", "", "constructor", "__proto__", "toString", "TAB.NEW", " tab.new", "tab.mute", "view.source"] {
            assert_eq!(command_id(id), None, "{id:?}");
            assert_eq!(command_label(id), None);
        }
        let mut ids: Vec<_> = COMMANDS.iter().map(|(id, _)| *id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), COMMANDS.len());
        assert!(COMMANDS.iter().all(|(id, label)| !id.is_empty() && !label.is_empty()));
        for id in ["tab.go", "tab.toSpace", "space.go", "hint.stop", "overlay.close"] {
            assert!(is_hidden_command(id) && command_id(id).is_some());
        }
        assert!(!is_hidden_command("tab.new"));
        assert!(!is_hidden_command("constructor"));
    }

    #[test]
    fn bindings() {
        assert_eq!(parse_binding("tab.next"), Some(Bound { command: "tab.next", arg: None }));
        assert_eq!(parse_binding("space.go:3"), Some(Bound { command: "space.go", arg: Some(3) }));
        assert_eq!(parse_binding(" tab.go : 9 "), Some(Bound { command: "tab.go", arg: Some(9) }));
        for bad in [
            "",
            "nope",
            "constructor",
            "__proto__:1",
            ":3",
            "space.go:x",
            "space.go:1.5",
            "space.go:",
            "space.go: ",
            "space.go:2:3",
            "space.go:2:",
            "space.go:1e3",
            "space.go:0x10",
            "space.go:Infinity",
            "space.go:-1",
            "space.go:+1",
            "space.go:99999999999999999999",
            "space.go:١",
        ] {
            assert_eq!(parse_binding(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn default_chords_on_both_platforms() {
        for mac in [false, true] {
            let m = mod_key(mac);
            let map = chords(&[], mac);
            for (chord, bound) in &map {
                assert_eq!(normalize_chord(chord, mac).as_deref(), Some(chord.as_str()));
                assert!(command_id(bound.command).is_some());
            }
            assert_eq!(hit(&map, down("t", m)), Some(("tab.new", None)));
            assert_eq!(hit(&map, down("w", m)), Some(("tab.close", None)));
            assert_eq!(hit(&map, down(if mac { "t" } else { "T" }, &format!("{m}+shift"))), Some(("tab.reopen", None)));
            assert_eq!(hit(&map, down("Tab", "ctrl")), Some(("tab.next", None)));
            assert_eq!(hit(&map, down("Tab", "ctrl+shift")), Some(("tab.prev", None)));
            for n in 1..=9u32 {
                assert_eq!(hit(&map, down(&n.to_string(), m)), Some(("tab.go", Some(n))));
            }
            assert_eq!(hit(&map, down("0", m)), Some(("view.zoomReset", None)));
            // Zoom on US and Norwegian layouts.
            assert_eq!(hit(&map, down_code("+", &format!("{m}+shift"), "Equal")), Some(("view.zoomIn", None)));
            assert_eq!(hit(&map, down_code("=", m, "Equal")), Some(("view.zoomIn", None)));
            assert_eq!(hit(&map, down_code("-", m, "Minus")), Some(("view.zoomOut", None)));
            assert_eq!(hit(&map, down_code("+", m, "Minus")), Some(("view.zoomIn", None)));
            assert_eq!(hit(&map, down_code("-", m, "Slash")), Some(("view.zoomOut", None)));
            // The other platform's Mod does nothing; the dropped Mod+U is gone.
            assert_eq!(hit(&map, down("t", if mac { "ctrl" } else { "meta" })), None);
            assert_eq!(hit(&map, down("u", m)), None);
            // Plain typing is not bound.
            for k in ["a", "t", "T", "1", " ", "Enter", "Backspace", "Escape", "Tab", "+", "-", "=", "?", "ArrowLeft"] {
                assert_eq!(hit(&map, down(k, "")), None, "{k}");
                assert_eq!(hit(&map, down(k, "shift")), None, "shift {k}");
            }
            // Select-all on AZERTY (physical KeyQ) is not quit.
            assert_eq!(hit(&map, down_code("a", m, "KeyQ")), None);
            assert_eq!(hit(&map, down_code("q", m, "KeyA")), Some(("app.quit", None)));
        }
    }

    #[test]
    fn spaces_use_alt_digits_off_macos() {
        let map = chords(&[], false);
        for n in 1..=9u32 {
            assert_eq!(hit(&map, down(&n.to_string(), "alt")), Some(("space.go", Some(n))));
        }
        assert_eq!(hit(&map, down("ArrowLeft", "alt")), Some(("nav.back", None)));
        assert_eq!(hit(&map, down("ArrowRight", "alt")), Some(("nav.forward", None)));
        assert_eq!(hit(&map, down("F11", "")), Some(("view.fullscreen", None)));
        // AltGr+digit (Ctrl+Alt on Windows) types a character.
        assert_eq!(hit(&map, down_code("[", "ctrl+alt", "Digit8")), None);
    }

    #[test]
    fn spaces_use_ctrl_digits_on_macos_so_option_can_type() {
        let map = chords(&[], true);
        for n in 1..=9u32 {
            assert_eq!(hit(&map, down(&n.to_string(), "ctrl")), Some(("space.go", Some(n))));
        }
        // Norwegian Mac: Option+7/8/9 type | [ ] and must reach the page.
        for (key, code) in [("|", "Digit7"), ("[", "Digit8"), ("]", "Digit9"), ("¡", "Digit1")] {
            assert_eq!(hit(&map, down_code(key, "alt", code)), None, "{key}");
        }
        assert_eq!(hit(&map, down("[", "meta")), Some(("nav.back", None)));
        assert_eq!(hit(&map, down("]", "meta")), Some(("nav.forward", None)));
        assert_eq!(hit(&map, down_code("å", "meta", "BracketLeft")), Some(("nav.back", None)));
        assert_eq!(hit(&map, down("f", "ctrl+meta")), Some(("view.fullscreen", None)));
    }

    #[test]
    fn chord_overrides() {
        for mac in [false, true] {
            let m = mod_key(mac);
            let map = chords(&[("mod+j", Some("tab.next")), ("Mod+T", None), ("Alt+9", Some("space.go:3"))], mac);
            assert_eq!(hit(&map, down("j", m)), Some(("tab.next", None)));
            assert_eq!(hit(&map, down("t", m)), None);
            assert_eq!(hit(&map, down_code(if mac { "ª" } else { "9" }, "alt", "Digit9")), Some(("space.go", Some(3))));
            assert_eq!(hit(&map, down("w", m)), Some(("tab.close", None)));

            // Written differently, it still replaces the default.
            let map = chords(&[("shift+MOD+t", Some("tab.duplicate"))], mac);
            assert_eq!(hit(&map, down("t", &format!("{m}+shift"))), Some(("tab.duplicate", None)));
            assert_eq!(map.len(), chords(&[], mac).len());
        }
    }

    #[test]
    fn invalid_chord_overrides_are_ignored() {
        for mac in [false, true] {
            let map = chords(
                &[
                    ("Mod+T", Some("no.such.command")),
                    ("Mod+W", Some("constructor")),
                    ("Mod+L", Some("")),
                    ("Mod+K", Some("tab.mute")),
                    ("Hyper+X", Some("tab.new")),
                    ("", Some("tab.new")),
                    ("Ctrl+", Some("tab.new")),
                    ("Mod+R", Some("space.go:abc")),
                    ("__proto__+T", Some("tab.new")),
                    ("Nope+Q", None),
                ],
                mac,
            );
            assert_eq!(map, chords(&[], mac));
        }
    }

    #[test]
    fn default_tree_shape() {
        let root = tree(&[]);
        assert_eq!(cmd(&root, &["t"]), Some("tab.new"));
        assert_eq!(cmd(&root, &["x"]), Some("tab.close"));
        assert_eq!(cmd(&root, &["f"]), Some("hint.open"));
        assert_eq!(cmd(&root, &["F"]), Some("hint.newtab"));
        // Case matters: T is a group, t is a command.
        assert!(!at(&root, &["T"]).unwrap().children.is_empty());
        assert_eq!(cmd(&root, &["T"]), None);
        assert_eq!(cmd(&root, &["T", "p"]), Some("tab.pin"));
        // Dropped features.
        assert!(at(&root, &["T", "m"]).is_none());
        assert!(at(&root, &["v", "s"]).is_none());
        for n in 1..=9u32 {
            let d = n.to_string();
            let space = at(&root, &[&d]).unwrap();
            assert_eq!((space.command, space.arg), (Some("space.go"), Some(n)));
            let moved = at(&root, &["s", "m", &d]).unwrap();
            assert_eq!((moved.command, moved.arg), (Some("tab.toSpace"), Some(n)));
        }
        assert!(at(&root, &["0"]).is_none());
        for path in [&["j"][..], &["k"], &["h"], &["l"], &["T", "<"], &["T", ">"], &["s", "n"], &["v", "+"], &["v", "-"]] {
            assert!(at(&root, path).unwrap().sticky, "{path:?}");
        }
        for path in [&["t"][..], &["x"], &["q"], &["v", "0"], &["T", "p"]] {
            assert!(!at(&root, path).unwrap().sticky, "{path:?}");
        }
    }

    #[test]
    fn every_node_is_a_labelled_group_or_command_with_unique_reachable_keys() {
        fn walk(node: &LeaderNode) {
            assert!(!node.label.is_empty());
            if node.children.is_empty() {
                assert!(node.command.is_some_and(|c| command_id(c).is_some()));
                return;
            }
            assert!(node.command.is_none());
            let mut keys: Vec<_> = node.children.iter().map(|(k, _)| k).collect();
            assert!(keys.iter().all(|k| is_leader_key(k)));
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), node.children.len());
            let shown: Vec<_> = which_items(node).into_iter().map(|i| i.key).collect();
            let mut unique = shown.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), shown.len());
            node.children.iter().for_each(|(_, c)| walk(c));
        }
        walk(&tree(&[]));
        walk(&tree(&[("T p", None), ("g h", Some("nav.home")), ("x", Some("tab.pin")), ("a b c", Some("space.go:2"))]));
    }

    #[test]
    fn node_at_paths() {
        let root = tree(&[]);
        assert_eq!(at(&root, &[]).unwrap().label, "keys");
        assert!(at(&root, &["Z"]).is_none());
        assert!(at(&root, &["t", "x"]).is_none());
        assert!(at(&root, &["T", "nope"]).is_none());
        for k in ["constructor", "__proto__", "toString", "hasOwnProperty", "valueOf", "", " ", "label", "children"] {
            assert!(at(&root, &[k]).is_none(), "{k:?}");
            assert!(at(&root, &["T", k]).is_none());
        }
    }

    #[test]
    fn leader_overrides() {
        let root = tree(&[("T p", None), ("g h", Some("nav.home")), ("x", Some("tab.pin"))]);
        assert!(at(&root, &["T", "p"]).is_none());
        assert_eq!(cmd(&root, &["T", "d"]), Some("tab.duplicate"));
        assert!(!at(&root, &["g"]).unwrap().children.is_empty());
        assert_eq!(cmd(&root, &["g", "h"]), Some("nav.home"));
        assert_eq!(at(&root, &["g", "h"]).unwrap().label, "home page");
        assert_eq!(cmd(&root, &["x"]), Some("tab.pin"));
        // A replaced key keeps its place in the menu.
        let pos = |r: &LeaderNode| r.children.iter().position(|(k, _)| k == "x");
        assert_eq!(pos(&root), pos(&tree(&[])));

        let root = tree(&[("g 3", Some("space.go:3")), ("  y   z  ", Some("nav.home")), ("y", None)]);
        let node = at(&root, &["g", "3"]).unwrap();
        assert_eq!((node.command, node.arg, node.label.as_str()), (Some("space.go"), Some(3), "go to space 3"));
        // BTreeMap order: "  y   z  " is applied before "y", while y is still a command.
        assert!(at(&root, &["y"]).is_none());
    }

    #[test]
    fn a_path_through_a_command_is_refused_until_it_is_unbound() {
        assert_eq!(cmd(&tree(&[("t a", Some("nav.home"))]), &["t"]), Some("tab.new"));
        // "t" sorts before "t a", so the unbind is applied first.
        let root = tree(&[("t", None), ("t a", Some("nav.home"))]);
        assert_eq!(cmd(&root, &["t", "a"]), Some("nav.home"));
    }

    #[test]
    fn invalid_leader_overrides_change_nothing() {
        let plain = dump(&tree(&[]));
        let bad = tree(&[
            ("z q", Some("no.such.command")),
            ("x", Some("bogus")),
            ("w w", Some("space.go:abc")),
            ("T m", Some("tab.mute")),
            ("z q", None),
            ("Z", None),
            ("T Z", None),
            ("a b c d", None),
            ("", Some("tab.new")),
            ("   ", Some("tab.new")),
            // Keys the menu can never deliver.
            ("constructor", Some("tab.pin")),
            ("__proto__", Some("tab.pin")),
            ("__proto__ a", Some("tab.pin")),
            ("T __proto__", Some("tab.pin")),
            ("toString x", None),
            ("Escape", Some("tab.pin")),
            ("g Backspace", Some("tab.pin")),
            ("ab", Some("tab.pin")),
        ]);
        assert_eq!(dump(&bad), plain);
    }

    #[test]
    fn named_keys_can_be_bound() {
        let root = tree(&[("Space", Some("palette.open")), ("g Enter", Some("nav.home")), ("é", Some("tab.pin"))]);
        assert_eq!(cmd(&root, &["Space"]), Some("palette.open"));
        assert_eq!(cmd(&root, &["g", "Enter"]), Some("nav.home"));
        assert_eq!(cmd(&root, &["é"]), Some("tab.pin"));
    }

    #[test]
    fn emptied_groups_disappear() {
        let root = tree(&[(", l", None), (", e", None), (", r", None), ("s m 1", None)]);
        assert!(at(&root, &[","]).is_none());
        assert!(at(&root, &["s", "m"]).is_some());
        let all: Vec<_> = (1..=9).map(|d| (format!("s m {d}"), None)).collect();
        let root = build_tree(&all.into_iter().collect());
        assert!(at(&root, &["s", "m"]).is_none());
        assert_eq!(cmd(&root, &["s", "n"]), Some("space.next"));
    }

    #[test]
    fn which_key_entries() {
        let root = tree(&[]);
        let items = which_items(&root);
        let find = |key: &str| items.iter().find(|i| i.key == key).cloned();
        assert_eq!(find("t"), Some(WhichItem { key: "t".into(), label: "new tab".into(), group: false, sticky: false }));
        assert!(find("j").is_some_and(|i| i.sticky && !i.group));
        assert_eq!(find("T"), Some(WhichItem { key: "T".into(), label: "tab".into(), group: true, sticky: false }));
        // The digit range is one entry, listed last.
        assert_eq!(items.first().map(|i| i.key.as_str()), Some("o"));
        assert_eq!(items.last(), Some(&WhichItem { key: "1-9".into(), label: "go to space".into(), group: false, sticky: false }));
        assert_eq!(items.iter().filter(|i| i.key == "1-9").count(), 1);
        assert!(items.iter().all(|i| !i.key.bytes().all(|b| b.is_ascii_digit())));
        assert_eq!(
            which_items(at(&root, &["s", "m"]).unwrap()),
            [WhichItem { key: "1-9".into(), label: "move tab to space".into(), group: false, sticky: false }]
        );
        let view: Vec<_> = which_items(at(&root, &["v"]).unwrap()).into_iter().map(|i| i.key).collect();
        assert_eq!(view, ["+", "-", "0", "f", "b", "d", "p"]);
        assert!(which_items(at(&root, &["t"]).unwrap()).is_empty());

        let custom = tree(&[("T p", None), ("g h", Some("nav.home"))]);
        assert!(which_items(at(&custom, &["T"]).unwrap()).iter().all(|i| i.key != "p"));
        assert!(which_items(&custom).iter().any(|i| i.key == "g" && i.group));
        assert_eq!(
            which_items(at(&custom, &["g"]).unwrap()),
            [WhichItem { key: "h".into(), label: "home page".into(), group: false, sticky: false }]
        );
        assert_eq!(serde_json::to_string(&find("j")).unwrap(), r#"{"key":"j","label":"next tab","group":false,"sticky":true}"#);
    }

    #[test]
    fn shortcut_index_lists_sequences_then_chords() {
        let index = shortcut_index(&chords(&[], false), &tree(&[]), "alt", false);
        assert_eq!(index["tab.new"], ["alt t", "Ctrl+T"]);
        assert_eq!(index["tab.pin"], ["alt T p"]);
        assert_eq!(index["nav.reload"], ["alt r", "Ctrl+R", "F5"]);
        assert_eq!(index["view.zoomIn"], ["alt v +", "Ctrl+=", "Ctrl+Plus"]);
        // Ranges appear once; chords that carry an argument are left out.
        assert_eq!(index["space.go"], ["alt 1-9"]);
        assert_eq!(index["tab.toSpace"], ["alt s m 1-9"]);
        assert!(!index.contains_key("tab.go"));
        for (command, list) in &index {
            assert!(command_id(command).is_some());
            let mut unique = list.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), list.len());
        }
        // Stable across calls despite hash maps.
        for _ in 0..20 {
            assert_eq!(shortcut_index(&chords(&[], false), &tree(&[]), "alt", false), index);
        }
    }

    #[test]
    fn shortcut_index_follows_overrides_and_platform() {
        let index = shortcut_index(
            &chords(&[("Mod+T", None), ("mod+j", Some("tab.next"))], true),
            &tree(&[("t", None), ("g h", Some("nav.home"))]),
            "opt",
            true,
        );
        assert!(!index.contains_key("tab.new"));
        assert_eq!(index["tab.next"], ["opt j", "Cmd+J", "Ctrl+Tab"]);
        assert_eq!(index["nav.home"], ["opt g h", "Opt+Home"]);
        assert_eq!(index["view.fullscreen"], ["opt v f", "Ctrl+Cmd+F"]);
    }
}
