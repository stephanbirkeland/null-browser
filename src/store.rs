//! Settings, session, history and bookmarks as small JSON files in the data directory.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const HISTORY_LIMIT: usize = 5000;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Show assisted key labels: the which-key panel and the hint in the bar.
    pub labels: bool,
    /// Milliseconds before the which-key panel appears. 0 = instantly.
    pub label_delay: u64,
    /// A modifier to tap ("Alt", "Control", "Shift", "Meta") or a chord ("Ctrl+Space").
    pub leader: String,
    /// "top", "bottom" or "hidden".
    pub bar: String,
    /// Search URL; %s is replaced by the query.
    pub search: String,
    /// Page opened by nav.home. Empty = blank page.
    pub home: String,
    /// Restore tabs and spaces on start.
    pub restore: bool,
    /// Extra link types handed to the system's app for them, such as "msteams".
    pub apps: Vec<String>,
    /// Chord overrides: chord -> command id ("space.go:2" passes an argument), null unbinds.
    pub keys: BTreeMap<String, Option<String>>,
    /// Leader sequence overrides: "T p" -> command id, null unbinds.
    pub leader_keys: BTreeMap<String, Option<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            labels: true,
            label_delay: 0,
            leader: "Alt".into(),
            bar: "top".into(),
            search: "https://duckduckgo.com/?q=%s".into(),
            home: String::new(),
            restore: true,
            apps: Vec::new(),
            keys: BTreeMap::new(),
            leader_keys: BTreeMap::new(),
        }
    }
}

/// The most link types the `apps` setting may list.
const MAX_APPS: usize = 32;

/// Whether `scheme` (lower case, no colon) may be handed to another app: a well-formed URL
/// scheme that is not one the browser itself loads or runs.
pub fn is_app_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    // One letter would be a Windows drive ("c:/..."), which the system opens as a file.
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && (2..=32).contains(&scheme.len())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"+-.".contains(&b))
        && !matches!(scheme, "http" | "https" | "file" | "about" | "blob" | "data" | "javascript" | "vbscript" | "view-source" | "ws" | "wss")
        // Windows handlers that run commands or searches from a link.
        && !matches!(scheme, "ms-msdt" | "search-ms" | "search" | "shell" | "ms-officecmd")
}

/// The `apps` setting: a list of link types such as "msteams" or "zoommtg:".
fn apps(raw: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in raw.and_then(Value::as_array).into_iter().flatten() {
        let Some(text) = item.as_str() else { continue };
        let scheme = text.trim().trim_end_matches("//").trim_end_matches(':').to_ascii_lowercase();
        if is_app_scheme(&scheme) && !out.contains(&scheme) && out.len() < MAX_APPS {
            out.push(scheme);
        }
    }
    out
}

/// Coerce whatever is in settings.json into valid settings; bad values fall back to defaults.
pub fn parse_settings(raw: &Value) -> Settings {
    let d = Settings::default();
    let text = |key: &str, fallback: &str| -> String {
        raw.get(key).and_then(Value::as_str).unwrap_or(fallback).to_string()
    };
    let flag = |key: &str, fallback: bool| raw.get(key).and_then(Value::as_bool).unwrap_or(fallback);
    let map = |key: &str| -> BTreeMap<String, Option<String>> {
        let mut out = BTreeMap::new();
        if let Some(obj) = raw.get(key).and_then(Value::as_object) {
            for (k, v) in obj {
                match v {
                    Value::String(s) => {
                        out.insert(k.clone(), Some(s.clone()));
                    }
                    Value::Null => {
                        out.insert(k.clone(), None);
                    }
                    _ => {}
                }
            }
        }
        out
    };
    let bar = text("bar", &d.bar);
    let leader = text("leader", &d.leader).trim().to_string();
    let search = text("search", &d.search);
    Settings {
        labels: flag("labels", d.labels),
        label_delay: raw.get("labelDelay").and_then(Value::as_u64).unwrap_or(d.label_delay).min(5000),
        leader: if leader.is_empty() { d.leader } else { leader },
        bar: if matches!(bar.as_str(), "top" | "bottom" | "hidden") { bar } else { d.bar },
        search: if search.is_empty() { d.search } else { search },
        home: text("home", &d.home),
        restore: flag("restore", d.restore),
        apps: apps(raw.get("apps")),
        keys: map("keys"),
        leader_keys: map("leaderKeys"),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedSpace {
    #[serde(default)]
    pub name: String,
    /// "#rrggbb"; empty means the default colour of that slot.
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub tabs: Vec<SavedTab>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedSession {
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub spaces: Vec<SavedSpace>,
    /// Window size in logical pixels.
    #[serde(default)]
    pub size: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Visit {
    url: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    count: u32,
    /// Milliseconds since the Unix epoch.
    #[serde(default)]
    last: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bookmark {
    url: String,
    #[serde(default)]
    title: String,
}

pub struct SearchHit {
    pub url: String,
    pub title: String,
    pub bookmark: bool,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// Write through a temporary file so a crash never leaves a half-written file.
fn write_json<T: Serialize>(path: &Path, data: &T) {
    let tmp = path.with_extension("tmp");
    let result = serde_json::to_string_pretty(data)
        .map_err(std::io::Error::other)
        .and_then(|text| fs::write(&tmp, text))
        .and_then(|_| fs::rename(&tmp, path));
    if let Err(err) = result {
        eprintln!("null: could not write {}: {err}", path.display());
    }
}

pub struct Store {
    dir: PathBuf,
    /// False in incognito: nothing about browsing is written to disk.
    persist: bool,
    pub settings: Settings,
    history: HashMap<String, Visit>,
    bookmarks: Vec<Bookmark>,
    history_dirty: bool,
    /// False when settings.json exists but could not be parsed; it is then never overwritten.
    settings_ok: bool,
    /// Zoom factor per site (host name), for the sites where it is not 100 %.
    zoom: BTreeMap<String, f64>,
}

/// The most sites a zoom level is remembered for.
const MAX_ZOOM_SITES: usize = 2000;

/// What a zoom level is remembered under: the host of a web page.
fn site_of(url: &str) -> Option<String> {
    let url = url::Url::parse(url).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    url.host_str().map(str::to_ascii_lowercase)
}

fn valid_zoom(factor: f64) -> bool {
    (0.25..=5.0).contains(&factor)
}

impl Store {
    pub fn new(dir: PathBuf, persist: bool) -> Self {
        let _ = fs::create_dir_all(&dir);
        // History and open tabs are nobody else's business on a shared machine.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        }
        let mut store = Store {
            dir,
            persist,
            settings: Settings::default(),
            history: HashMap::new(),
            bookmarks: Vec::new(),
            history_dirty: false,
            settings_ok: true,
            zoom: BTreeMap::new(),
        };
        store.load_settings();
        if let Some(Value::Object(sites)) = read_json(&store.file("zoom.json")) {
            store.zoom = sites
                .into_iter()
                .filter_map(|(site, factor)| factor.as_f64().filter(|f| valid_zoom(*f)).map(|f| (site, f)))
                .take(MAX_ZOOM_SITES)
                .collect();
        }
        if let Some(visits) = read_json(&store.file("history.json")).and_then(|v| serde_json::from_value::<Vec<Visit>>(v).ok()) {
            store.history = visits.into_iter().map(|v| (v.url.clone(), v)).collect();
        }
        if let Some(marks) = read_json(&store.file("bookmarks.json")).and_then(|v| serde_json::from_value::<Vec<Bookmark>>(v).ok()) {
            store.bookmarks = marks;
        }
        store
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// The zoom factor remembered for the site of `url`; 1.0 when there is none.
    pub fn site_zoom(&self, url: &str) -> f64 {
        site_of(url).and_then(|site| self.zoom.get(&site).copied()).unwrap_or(1.0)
    }

    /// Remember `factor` for the site of `url`. 100 % is the default and is forgotten.
    pub fn set_site_zoom(&mut self, url: &str, factor: f64) {
        let Some(site) = site_of(url) else { return };
        if (factor - 1.0).abs() < 0.001 || !valid_zoom(factor) {
            if self.zoom.remove(&site).is_none() {
                return;
            }
        } else {
            if self.zoom.len() >= MAX_ZOOM_SITES && !self.zoom.contains_key(&site) {
                return;
            }
            self.zoom.insert(site, factor);
        }
        if self.persist {
            write_json(&self.file("zoom.json"), &self.zoom);
        }
    }

    pub fn settings_path(&self) -> PathBuf {
        self.file("settings.json")
    }

    pub fn load_settings(&mut self) {
        let path = self.settings_path();
        let raw = read_json(&path);
        self.settings_ok = raw.is_some() || !path.exists();
        self.settings = parse_settings(&raw.unwrap_or(Value::Null));
        // Create the file on first run so there is something to edit.
        if !path.exists() {
            self.save_settings();
        }
    }

    /// Returns false, without writing, when the file on disk has a syntax error: saving
    /// would replace the user's bindings with defaults.
    pub fn save_settings(&self) -> bool {
        if self.settings_ok {
            write_json(&self.settings_path(), &self.settings);
        }
        self.settings_ok
    }

    pub fn load_session(&self) -> Option<SavedSession> {
        if !self.persist {
            return None;
        }
        let mut session: SavedSession = serde_json::from_value(read_json(&self.file("session.json"))?).ok()?;
        if let Some((w, h)) = session.size {
            if !(w.is_finite() && h.is_finite() && w >= 300.0 && h >= 200.0) {
                session.size = None;
            }
        }
        Some(session)
    }

    pub fn save_session(&self, session: &SavedSession) {
        if self.persist {
            write_json(&self.file("session.json"), session);
        }
    }

    pub fn add_visit(&mut self, url: &str, title: &str) {
        if !self.persist || !crate::url::is_web_url(url) {
            return;
        }
        let visit = self.history.entry(url.to_string()).or_insert_with(|| Visit {
            url: url.to_string(),
            title: String::new(),
            count: 0,
            last: 0,
        });
        visit.count += 1;
        visit.last = now_ms();
        if !title.is_empty() {
            visit.title = title.to_string();
        }
        self.history_dirty = true;
    }

    /// Titles arrive after navigation; attach them to the recorded visit.
    pub fn set_title(&mut self, url: &str, title: &str) {
        if let Some(visit) = self.history.get_mut(url) {
            if !title.is_empty() && visit.title != title {
                visit.title = title.to_string();
                self.history_dirty = true;
            }
        }
    }

    pub fn flush_history(&mut self) {
        if !self.persist || !self.history_dirty {
            return;
        }
        self.history_dirty = false;
        let mut visits: Vec<Visit> = self.history.values().cloned().collect();
        visits.sort_by_key(|v| std::cmp::Reverse(v.last));
        if visits.len() > HISTORY_LIMIT {
            visits.truncate(HISTORY_LIMIT);
            self.history = visits.iter().map(|v| (v.url.clone(), v.clone())).collect();
        }
        write_json(&self.file("history.json"), &visits);
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    /// Returns true when the page is bookmarked after the call.
    pub fn toggle_bookmark(&mut self, url: &str, title: &str) -> bool {
        let added = match self.bookmarks.iter().position(|b| b.url == url) {
            Some(i) => {
                self.bookmarks.remove(i);
                false
            }
            None => {
                self.bookmarks.push(Bookmark { url: url.to_string(), title: title.to_string() });
                true
            }
        };
        write_json(&self.file("bookmarks.json"), &self.bookmarks);
        added
    }

    /// Bookmarks matching every word of the query (all of them for an empty query), newest first.
    pub fn bookmarks(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
        self.bookmarks
            .iter()
            .rev()
            .filter(|b| {
                let hay = format!("{} {}", b.url, b.title).to_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .take(limit)
            .map(|b| SearchHit { url: b.url.clone(), title: b.title.clone(), bookmark: true })
            .collect()
    }

    /// Visited pages matching every word of the query, most recent first.
    pub fn recent(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
        let mut visits: Vec<&Visit> = self
            .history
            .values()
            .filter(|v| {
                let hay = format!("{} {}", v.url, v.title).to_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect();
        visits.sort_by(|a, b| b.last.cmp(&a.last).then_with(|| a.url.cmp(&b.url)));
        visits
            .into_iter()
            .take(limit)
            .map(|v| SearchHit { url: v.url.clone(), title: v.title.clone(), bookmark: false })
            .collect()
    }

    /// Forget every visited page.
    pub fn clear_history(&mut self) {
        self.history.clear();
        self.history_dirty = false;
        if self.persist {
            write_json(&self.file("history.json"), &Vec::<Visit>::new());
        }
    }

    /// Bookmarks, then history, matching every word of the query; best first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let matches = |url: &str, title: &str| {
            let hay = format!("{url} {title}").to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        };
        let mut out: Vec<SearchHit> = self
            .bookmarks
            .iter()
            .filter(|b| matches(&b.url, &b.title))
            .map(|b| SearchHit { url: b.url.clone(), title: b.title.clone(), bookmark: true })
            .collect();
        let now = now_ms() as f64;
        let week = 7.0 * 86_400_000.0;
        // Frequently and recently visited pages rank first.
        let score = |v: &Visit| f64::from(v.count) / (1.0 + (now - v.last as f64).max(0.0) / week);
        let mut visits: Vec<&Visit> = self
            .history
            .values()
            .filter(|v| matches(&v.url, &v.title) && !out.iter().any(|hit| hit.url == v.url))
            .collect();
        visits.sort_by(|a, b| score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.url.cmp(&b.url)));
        out.extend(visits.into_iter().map(|v| SearchHit { url: v.url.clone(), title: v.title.clone(), bookmark: false }));
        out.truncate(limit);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("null-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn zoom_is_remembered_per_site() {
        let dir = temp_dir("zoom");
        let mut store = Store::new(dir.clone(), true);
        assert_eq!(store.site_zoom("https://a.example/x"), 1.0);
        store.set_site_zoom("https://A.example/x?y", 1.25);
        store.set_site_zoom("file:///tmp/x.html", 2.0);
        store.set_site_zoom("https://b.example/", 99.0);
        assert_eq!(store.site_zoom("http://a.example:8080/other"), 1.25);
        assert_eq!(store.site_zoom("https://b.example/"), 1.0);
        assert_eq!(store.site_zoom("file:///tmp/x.html"), 1.0);
        // It survives a restart, and going back to 100 % forgets the site.
        let mut again = Store::new(dir.clone(), true);
        assert_eq!(again.site_zoom("https://a.example/"), 1.25);
        again.set_site_zoom("https://a.example/", 1.0);
        assert_eq!(Store::new(dir.clone(), true).site_zoom("https://a.example/"), 1.0);
        // A private window reads what is there but writes nothing.
        again.set_site_zoom("https://a.example/", 1.5);
        let mut private = Store::new(dir.clone(), false);
        assert_eq!(private.site_zoom("https://a.example/"), 1.5);
        private.set_site_zoom("https://a.example/", 2.0);
        assert_eq!(Store::new(dir.clone(), true).site_zoom("https://a.example/"), 1.5);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn app_link_types_are_cleaned() {
        let s = parse_settings(&json!({ "apps": ["MSTeams", "zoommtg:", " slack:// ", "msteams", "https", "javascript:", "file", "bad scheme", "1abc", "", 7] }));
        assert_eq!(s.apps, ["msteams", "zoommtg", "slack"]);
        assert!(parse_settings(&json!({ "apps": "msteams" })).apps.is_empty());
        assert!(parse_settings(&json!({})).apps.is_empty());
        let many: Vec<String> = (0..100).map(|n| format!("app{n}")).collect();
        assert_eq!(parse_settings(&json!({ "apps": many })).apps.len(), MAX_APPS);
        assert!(is_app_scheme("web+thing") && is_app_scheme("ms-word"));
        assert!(!is_app_scheme("c") && !is_app_scheme("ms-msdt") && !is_app_scheme("search-ms"));
        assert!(!is_app_scheme("") && !is_app_scheme("MSTEAMS") && !is_app_scheme("a/b") && !is_app_scheme(&"a".repeat(33)));
    }

    #[test]
    fn settings_fall_back_on_bad_values() {
        let s = parse_settings(&json!({
            "labels": "yes", "labelDelay": -5, "leader": "  ", "bar": "left", "search": "",
            "keys": { "Mod+J": "tab.next", "Mod+T": null, "Mod+X": 3 }, "leaderKeys": []
        }));
        let d = Settings::default();
        assert_eq!(s.labels, d.labels);
        assert_eq!(s.label_delay, 0);
        assert_eq!(s.leader, "Alt");
        assert_eq!(s.bar, "top");
        assert_eq!(s.search, d.search);
        assert_eq!(s.keys.len(), 2);
        assert_eq!(s.keys["Mod+T"], None);
        assert!(s.leader_keys.is_empty());
        assert_eq!(parse_settings(&Value::Null), d);
        assert_eq!(parse_settings(&json!([1, 2])), d);
    }

    #[test]
    fn settings_accept_valid_values() {
        let s = parse_settings(&json!({ "labels": false, "labelDelay": 99999, "leader": "Ctrl+Space", "bar": "bottom" }));
        assert!(!s.labels);
        assert_eq!(s.label_delay, 5000);
        assert_eq!(s.leader, "Ctrl+Space");
        assert_eq!(s.bar, "bottom");
    }

    #[test]
    fn session_round_trip_and_first_run_settings_file() {
        let dir = temp_dir("session");
        let store = Store::new(dir.clone(), true);
        assert!(store.settings_path().exists());
        assert!(store.load_session().is_none());
        let session = SavedSession {
            active: 1,
            size: Some((900.0, 600.0)),
            spaces: vec![SavedSpace {
                name: "work".into(),
                color: "#e46876".into(),
                active: 0,
                tabs: vec![SavedTab { url: "https://a.example/".into(), title: "A".into(), pinned: true }],
            }],
        };
        store.save_session(&session);
        assert_eq!(Store::new(dir.clone(), true).load_session(), Some(session));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_broken_settings_file_is_never_overwritten() {
        let dir = temp_dir("broken");
        let _ = fs::create_dir_all(&dir);
        let broken = "{ \"labels\": false, }";
        fs::write(dir.join("settings.json"), broken).unwrap();
        let mut store = Store::new(dir.clone(), true);
        assert_eq!(store.settings, Settings::default());
        store.settings.labels = false;
        assert!(!store.save_settings());
        assert_eq!(fs::read_to_string(dir.join("settings.json")).unwrap(), broken);
        fs::write(dir.join("settings.json"), "{ \"labels\": false }").unwrap();
        store.load_settings();
        assert!(!store.settings.labels && store.save_settings());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn incognito_writes_no_browsing_data() {
        let dir = temp_dir("incognito");
        let mut store = Store::new(dir.clone(), false);
        store.add_visit("https://a.example/", "A");
        store.flush_history();
        store.save_session(&SavedSession::default());
        assert!(!dir.join("history.json").exists());
        assert!(!dir.join("session.json").exists());
        assert!(store.search("example", 5).is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn search_ranks_bookmarks_first_and_matches_all_words() {
        let dir = temp_dir("search");
        let mut store = Store::new(dir.clone(), true);
        store.add_visit("https://rust-lang.org/learn", "Learn Rust");
        store.add_visit("https://rust-lang.org/learn", "Learn Rust");
        store.add_visit("https://example.com/rust", "Rust example");
        store.add_visit("ftp://ignored.example/rust", "not web");
        assert!(store.toggle_bookmark("https://example.com/rust", "Rust example"));
        let hits = store.search("RUST", 10);
        assert_eq!(hits.len(), 2);
        assert!(hits[0].bookmark && hits[0].url == "https://example.com/rust");
        assert_eq!(store.search("rust learn", 10).len(), 1);
        assert!(store.search("   ", 10).is_empty());
        assert!(!store.toggle_bookmark("https://example.com/rust", ""));
        assert!(!store.is_bookmarked("https://example.com/rust"));
        store.flush_history();
        assert_eq!(Store::new(dir.clone(), true).search("learn", 10).len(), 1);
        assert_eq!(store.recent("", 10).len(), 2);
        assert_eq!(store.recent("learn", 10)[0].url, "https://rust-lang.org/learn");
        store.toggle_bookmark("https://b.example/", "Second");
        store.toggle_bookmark("https://c.example/", "Third");
        let marks = store.bookmarks("", 10);
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0].title, "Third");
        assert_eq!(store.bookmarks("second", 10).len(), 1);
        store.clear_history();
        assert!(store.recent("", 10).is_empty());
        assert!(Store::new(dir.clone(), true).recent("", 10).is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
