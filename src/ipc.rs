//! Data exchanged with the UI view. The wire format is described in PROTOCOL.md.

use crate::keymap::WhichItem;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct SpaceState {
    /// 1-based number shown to the user.
    pub n: usize,
    pub name: String,
    /// "#rrggbb".
    pub color: String,
    pub tabs: usize,
    pub active: bool,
}

#[derive(Serialize)]
pub struct TabState {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub pinned: bool,
    pub loading: bool,
}

#[derive(Serialize, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Overlay {
    None,
    /// `seq` changes on every open so the UI resets its input.
    Palette { mode: String, initial: String, seq: u32 },
    Find { seq: u32 },
}

#[derive(Serialize)]
pub struct FindState {
    /// Number of matches; -1 when unknown.
    pub matches: i64,
    /// Which match is selected, counting from 1; 0 when unknown.
    pub index: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiState {
    pub spaces: Vec<SpaceState>,
    pub tabs: Vec<TabState>,
    pub active_tab: u64,
    pub url: String,
    pub loading: bool,
    /// Zoom in percent.
    pub zoom: u32,
    pub bookmarked: bool,
    pub incognito: bool,
    pub bar: String,
    pub labels: bool,
    /// How the leader key is written in the bar, e.g. "alt".
    pub leader_label: String,
    pub mode: &'static str,
    /// Keys pressed so far in the leader sequence.
    pub pending: Vec<String>,
    /// Which-key entries to show; None when the panel is hidden.
    pub which: Option<Vec<WhichItem>>,
    pub overlay: Overlay,
    pub find: FindState,
    pub notice: String,
    pub window_height: f64,
    /// Colour of the space on screen.
    pub color: String,
    /// Space to leave at the left of the bar for the window buttons (macOS).
    pub inset: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PaletteItem {
    /// "tab", "url", "command" or "search".
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub detail: String,
    /// Tab id, URL, command id or search text depending on kind.
    pub value: String,
}

/// Messages from the UI view.
#[derive(Deserialize, Debug)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum UiMsg {
    Ready,
    Height { px: f64 },
    Close,
    Suggest { id: u64, mode: String, query: String },
    Submit { mode: String, text: String, item: Option<PaletteItem> },
    /// `next` moves to another match; without it the search stays where it is (typing).
    Find {
        text: String,
        forward: bool,
        #[serde(default)]
        next: bool,
    },
    SelectTab { id: u64 },
    CloseTab { id: u64 },
    SelectSpace { n: usize },
    /// The user pressed the mouse on an empty part of the bar: move the window.
    Drag,
}
