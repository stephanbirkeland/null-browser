#ifndef NULL_COMMANDS_H_
#define NULL_COMMANDS_H_

namespace null {

namespace vk {
constexpr int kBack    = 0x08;
constexpr int kTab     = 0x09;
constexpr int kReturn  = 0x0D;
constexpr int kEscape  = 0x1B;
constexpr int kHome    = 0x24;
constexpr int kLeft    = 0x25;
constexpr int kRight   = 0x27;
constexpr int kF5      = 0x74;
constexpr int kF6      = 0x75;
constexpr int kF11     = 0x7A;
constexpr int kF12     = 0x7B;
constexpr int k1 = '1', k2 = '2', k3 = '3', k4 = '4', k5 = '5';
constexpr int k6 = '6', k7 = '7', k8 = '8', k9 = '9';
}  // namespace vk

enum class Command : int {
    // Space switching (Alt+1..9)
    SwitchSpace1 = 100, SwitchSpace2, SwitchSpace3, SwitchSpace4, SwitchSpace5,
    SwitchSpace6, SwitchSpace7, SwitchSpace8, SwitchSpace9,

    // Move tab to space (Alt+Shift+1..9)
    MoveToSpace1 = 120, MoveToSpace2, MoveToSpace3, MoveToSpace4, MoveToSpace5,
    MoveToSpace6, MoveToSpace7, MoveToSpace8, MoveToSpace9,

    // Tab operations
    NewTab       = 200,
    CloseTab     = 201,
    PrevTab      = 202,
    NextTab      = 203,
    ReopenTab    = 204,
    DuplicateTab = 205,
    CopyUrl      = 206,
    MoveTabLeft  = 207,
    MoveTabRight = 208,
    PinTab       = 209,

    // Switch to tab by number (Ctrl+1..9)
    SwitchTab1 = 210, SwitchTab2, SwitchTab3, SwitchTab4, SwitchTab5,
    SwitchTab6, SwitchTab7, SwitchTab8, SwitchTab9,

    // UI
    FocusUrlBar  = 300,
    FocusUrlBar2 = 302,  // Ctrl+K alias
    TogglePanel  = 301,

    // Panel navigation (registered dynamically when panel is open)
    PanelDown    = 310,
    PanelUp      = 311,
    PanelConfirm = 312,
    PanelDismiss = 313,
    PanelClose   = 314,

    // Navigation
    GoBack      = 400,
    GoForward   = 401,
    Reload      = 402,
    HardReload  = 403,
    StopLoading = 404,
    GoHome      = 405,

    // Bookmarks
    BookmarkAdd   = 250,
    CloseOthers   = 251,
    CloseTabsRight = 252,
    MuteTab        = 253,
    CycleSpaces    = 254,
    NextSpace      = 255,
    PrevSpace      = 256,
    PasteAndGo     = 257,

    // View
    ZoomIn     = 410,
    ZoomOut    = 411,
    ZoomReset  = 412,
    FindInPage = 413,
    ViewSource = 414,

    // Window
    Fullscreen = 500,
    DevTools   = 501,
    QuitApp    = 502,
};

struct Keybinding {
    Command cmd;
    int     key_code;
    bool    shift, ctrl, alt;
};

inline constexpr Keybinding kDefaultBindings[] = {
    // Alt+1..9 → switch space
    {Command::SwitchSpace1, vk::k1, false, false, true},
    {Command::SwitchSpace2, vk::k2, false, false, true},
    {Command::SwitchSpace3, vk::k3, false, false, true},
    {Command::SwitchSpace4, vk::k4, false, false, true},
    {Command::SwitchSpace5, vk::k5, false, false, true},
    {Command::SwitchSpace6, vk::k6, false, false, true},
    {Command::SwitchSpace7, vk::k7, false, false, true},
    {Command::SwitchSpace8, vk::k8, false, false, true},
    {Command::SwitchSpace9, vk::k9, false, false, true},

    // Alt+Shift+1..9 → move tab to space
    {Command::MoveToSpace1, vk::k1, true, false, true},
    {Command::MoveToSpace2, vk::k2, true, false, true},
    {Command::MoveToSpace3, vk::k3, true, false, true},
    {Command::MoveToSpace4, vk::k4, true, false, true},
    {Command::MoveToSpace5, vk::k5, true, false, true},
    {Command::MoveToSpace6, vk::k6, true, false, true},
    {Command::MoveToSpace7, vk::k7, true, false, true},
    {Command::MoveToSpace8, vk::k8, true, false, true},
    {Command::MoveToSpace9, vk::k9, true, false, true},

    // Ctrl+1..9 → switch to tab
    {Command::SwitchTab1, vk::k1, false, true, false},
    {Command::SwitchTab2, vk::k2, false, true, false},
    {Command::SwitchTab3, vk::k3, false, true, false},
    {Command::SwitchTab4, vk::k4, false, true, false},
    {Command::SwitchTab5, vk::k5, false, true, false},
    {Command::SwitchTab6, vk::k6, false, true, false},
    {Command::SwitchTab7, vk::k7, false, true, false},
    {Command::SwitchTab8, vk::k8, false, true, false},
    {Command::SwitchTab9, vk::k9, false, true, false},

    // Tab ops
    {Command::NewTab,       'T', false, true, false},          // Ctrl+T
    {Command::NewTab,       'N', false, true, false},          // Ctrl+N (alias)
    {Command::CloseTab,     'W', false, true, false},          // Ctrl+W
    {Command::NextTab,      vk::kTab, false, true, false},     // Ctrl+Tab
    {Command::PrevTab,      vk::kTab, true,  true, false},     // Ctrl+Shift+Tab
    {Command::ReopenTab,    'T', true, true, false},           // Ctrl+Shift+T
    {Command::DuplicateTab, 'D', false, true, false},          // Ctrl+D
    {Command::CopyUrl,      'C', true, true, false},           // Ctrl+Shift+C
    {Command::MoveTabLeft,  vk::kLeft, true, true, false},     // Ctrl+Shift+Left
    {Command::MoveTabRight, vk::kRight, true, true, false},    // Ctrl+Shift+Right
    {Command::PinTab,       'X', true, true, false},            // Ctrl+Shift+X

    // Bookmarks
    {Command::BookmarkAdd, 'B', false, true, false},           // Ctrl+B
    {Command::CloseOthers, 'W', true, true, false},            // Ctrl+Shift+W
    {Command::MuteTab,    'M', false, true, false},            // Ctrl+M
    {Command::CycleSpaces, 'A', true, true, false},            // Ctrl+Shift+A
    {Command::PasteAndGo,  'V', true, true, false},            // Ctrl+Shift+V
    {Command::NextSpace,  0xDD, false, false, true},            // Alt+]
    {Command::PrevSpace,  0xDB, false, false, true},            // Alt+[

    // UI
    {Command::FocusUrlBar,  'L', false, true, false},           // Ctrl+L
    {Command::FocusUrlBar2, 'K', false, true, false},          // Ctrl+K (alias)
    {Command::FocusUrlBar2, 'D', false, false, true},          // Alt+D (alias)
    {Command::FocusUrlBar2, vk::kF6, false, false, false},    // F6 (alias)
    {Command::TogglePanel, 'P', false, true, false},           // Ctrl+P

    // Navigation
    {Command::GoBack,      vk::kLeft,  false, false, true},   // Alt+Left
    {Command::GoForward,   vk::kRight, false, false, true},   // Alt+Right
    {Command::Reload,      vk::kF5,    false, false, false},  // F5
    {Command::Reload,      'R', false, true, false},            // Ctrl+R
    {Command::HardReload,  'R', true, true, false},            // Ctrl+Shift+R
    // StopLoading removed from bindings — handled via PanelDismiss fallthrough
    {Command::PanelDismiss, vk::kEscape, false, false, false}, // Escape (universal)
    {Command::GoHome,      vk::kHome,  false, false, true},   // Alt+Home

    // View
    {Command::ZoomIn,     0xBB, false, true, false},           // Ctrl+=
    {Command::ZoomOut,    0xBD, false, true, false},           // Ctrl+-
    {Command::ZoomReset,  '0',  false, true, false},           // Ctrl+0
    // FindInPage removed — let CEF handle Ctrl+F natively
    {Command::ViewSource, 'U',  false, true, false},           // Ctrl+U

    // Note: Space/Shift+Space for page scroll are intentionally NOT registered
    // here so CEF handles them natively as scroll down/up.

    // Window
    {Command::Fullscreen, vk::kF11, false, false, false},      // F11
    {Command::DevTools,   vk::kF12, false, false, false},      // F12
    {Command::QuitApp,    'Q', true, true, false},              // Ctrl+Shift+Q
};

}  // namespace null

#endif  // NULL_COMMANDS_H_
