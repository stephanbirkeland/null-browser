#include "browser/window.h"

#include "include/cef_app.h"

#include <cstdio>
#include <fstream>
#include <sys/stat.h>
#include "include/views/cef_fill_layout.h"  // Required for SetToFillLayout()
#include "include/wrapper/cef_helpers.h"

namespace null {

static std::string JsStringEscape(const std::string& s) {
    std::string r;
    for (char c : s) {
        if (c == '\\') r += "\\\\";
        else if (c == '"') r += "\\\"";
        else if (c == '\n') r += "\\n";
        else r += c;
    }
    return r;
}

// --- NullBrowserViewDelegate ---

bool NullBrowserViewDelegate::OnPopupBrowserViewCreated(
    CefRefPtr<CefBrowserView> /*browser_view*/,
    CefRefPtr<CefBrowserView> popup_browser_view,
    bool /*is_devtools*/) {
    if (controller_) {
        controller_->HandlePopup(popup_browser_view);
        return true;
    }
    return false;
}

// --- New tab page ---

std::string NullWindowDelegate::NewTabPageHtml() {
    return "data:text/html;charset=utf-8,"
        "<html><head><title>new tab</title><style>"
        "*{margin:0;padding:0;box-sizing:border-box}"
        "body{background:%231a1a1a;color:%23808080;font-family:monospace;"
        "display:flex;align-items:center;justify-content:center;height:100vh;"
        "flex-direction:column;gap:28px;user-select:none}"
        "h1{color:%23484848;font-size:2.6em;letter-spacing:12px;font-weight:200}"
        ".ver{font-size:.7em;color:%23383838;letter-spacing:4px;margin-top:-16px}"
        "p{font-size:.85em;color:%23555}"
        "kbd{background:%23222;padding:3px 7px;border-radius:3px;"
        "color:%236b8aad;font-size:.85em;border:1px solid %232a2a2a}"
        ".g{display:flex;flex-wrap:wrap;gap:14px 24px;justify-content:center;"
        "max-width:560px}"
        ".k{font-size:.78em;color:%23555}"
        "hr{border:none;border-top:1px solid %23252525;width:340px}"
        "</style></head><body>"
        "<h1>null</h1>"
        "<div class='ver'>v1.3.0</div>"
        "<p><kbd>ctrl%2Bl</kbd> navigate</p>"
        "<hr>"
        "<div class='g'>"
        "<span class='k'><kbd>alt%2B1-9</kbd> spaces</span>"
        "<span class='k'><kbd>ctrl%2Bt</kbd> new tab</span>"
        "<span class='k'><kbd>ctrl%2Bp</kbd> panel</span>"
        "<span class='k'><kbd>ctrl%2Bw</kbd> close</span>"
        "<span class='k'><kbd>ctrl%2Bd</kbd> duplicate</span>"
        "<span class='k'><kbd>ctrl%2Bshift%2Bt</kbd> reopen</span>"
        "<span class='k'><kbd>f5</kbd> reload</span>"
        "<span class='k'><kbd>ctrl%2Bb</kbd> bookmark</span>"
        "<span class='k'><kbd>ctrl%2Bm</kbd> mute</span>"
        "<span class='k'><kbd>ctrl%2Bshift%2Bv</kbd> paste%26go</span>"
        "<span class='k'><kbd>ctrl%2Bshift%2Bq</kbd> quit</span>"
        "</div></body></html>";
}

// --- NullWindowDelegate ---

NullWindowDelegate::NullWindowDelegate() {
    handler_ = new NullHandler(this);
}

void NullWindowDelegate::OnWindowCreated(CefRefPtr<CefWindow> window) {
    CEF_REQUIRE_UI_THREAD();
    window_ = window;
    window_->SetToFillLayout();

    // Content panel holds the active browser view.
    // We swap views in this panel instead of the window directly,
    // because CEF Chrome style only allows one BrowserView per window.
    // Content panel: NO layout manager. We manually set bounds on the active
    // BrowserView to fill the panel. Inactive views are set to 0x0 size.
    // FillLayout forces ALL children to full size which breaks tab switching.
    content_ = CefPanel::CreatePanel(nullptr);
    window_->AddChildView(content_);

    overlay_bar_.Init(window_, this);
    side_panel_.Init(window_, this);

    RestoreSession();

    RegisterAccelerators();

    window_->Show();
    window_->Maximize();

    // After show/maximize, the content panel has proper bounds.
    // Re-apply bounds to the active browser view (it was added before layout).
    if (HasActiveTab()) {
        CefRect b = content_->GetBounds();
        if (b.width > 0 && b.height > 0) {
            ActiveSpace().ActiveTab().view->SetBounds(
                CefRect(0, 0, b.width, b.height));
        }
    }

    UpdateWindowTitle();
}

void NullWindowDelegate::OnWindowDestroyed(CefRefPtr<CefWindow> window) {
    CEF_REQUIRE_UI_THREAD();
    SaveSessionState();
    handler_->SetController(nullptr);
    overlay_bar_.Shutdown();
    side_panel_.Shutdown();
    window_ = nullptr;
}

bool NullWindowDelegate::CanClose(CefRefPtr<CefWindow>) { return true; }
CefSize NullWindowDelegate::GetPreferredSize(CefRefPtr<CefView>) { return CefSize(1280, 800); }
bool NullWindowDelegate::IsFrameless(CefRefPtr<CefWindow>) { return true; }

// --- Accelerators ---

void NullWindowDelegate::RegisterAccelerators() {
    for (const auto& kb : kDefaultBindings) {
        window_->SetAccelerator(
            static_cast<int>(kb.cmd), kb.key_code,
            kb.shift, kb.ctrl, kb.alt, true);
    }
}

bool NullWindowDelegate::OnAccelerator(CefRefPtr<CefWindow>, int command_id) {
    CEF_REQUIRE_UI_THREAD();
    auto cmd = static_cast<Command>(command_id);

    // Space switching
    if (cmd >= Command::SwitchSpace1 && cmd <= Command::SwitchSpace9) {
        SwitchToSpace(static_cast<int>(cmd) - static_cast<int>(Command::SwitchSpace1));
        return true;
    }

    // Tab switching by number (Ctrl+1..9)
    if (cmd >= Command::SwitchTab1 && cmd <= Command::SwitchTab9) {
        int tab_index = static_cast<int>(cmd) - static_cast<int>(Command::SwitchTab1);
        if (HasActiveTab() && tab_index < ActiveSpace().TabCount())
            SwitchToTab(tab_index);
        return true;
    }

    // Move tab to space
    if (cmd >= Command::MoveToSpace1 && cmd <= Command::MoveToSpace9) {
        MoveTabToSpace(static_cast<int>(cmd) - static_cast<int>(Command::MoveToSpace1));
        return true;
    }

    switch (cmd) {
        case Command::NewTab:
            AddTab("about:blank");
            overlay_bar_.Activate();
            overlay_bar_.SetUrl("");
            overlay_bar_.FocusUrlField();
            return true;

        case Command::CloseTab:
            if (auto* tab = SafeActiveTab()) {
                if (tab->pinned) return true;  // Can't close pinned tabs
            }
            CloseCurrentTab();
            return true;

        case Command::PinTab:
            if (auto* tab = SafeActiveTab()) {
                tab->pinned = !tab->pinned;
                UpdateWindowTitle();
                RefreshPanelIfVisible();
            }
            return true;

        case Command::NextTab: {
            if (side_panel_.IsVisible()) return true;
            NextTab();
            return true;
        }

        case Command::PrevTab:
            PrevTab();
            return true;

        case Command::ReopenTab:
            ReopenClosedTab();
            return true;

        case Command::DuplicateTab:
            if (auto* tab = SafeActiveTab()) {
                std::string url = tab->url;
                if (!url.empty() && url.find("data:") != 0 && url != "about:blank") AddTab(url);
            }
            return true;

        case Command::CopyUrl:
            if (auto b = ActiveBrowser()) {
                std::string url_str = b->GetMainFrame()->GetURL().ToString();
                std::string js = "navigator.clipboard.writeText(\"" +
                    JsStringEscape(url_str) + "\")";
                b->GetMainFrame()->ExecuteJavaScript(js, "null://copy", 0);
            }
            return true;

        case Command::MoveTabLeft: {
            if (!HasActiveTab()) return true;
            auto& sp = ActiveSpace();
            int idx = sp.ActiveIndex();
            if (idx > 0) { sp.MoveTab(idx, idx - 1); RefreshPanelIfVisible(); }
            return true;
        }

        case Command::MoveTabRight: {
            if (!HasActiveTab()) return true;
            auto& sp = ActiveSpace();
            int idx = sp.ActiveIndex();
            if (idx < sp.TabCount() - 1) { sp.MoveTab(idx, idx + 1); RefreshPanelIfVisible(); }
            return true;
        }

        case Command::BookmarkAdd:
            if (auto* tab = SafeActiveTab()) {
                if (!tab->url.empty() && tab->url.find("data:") != 0) {
                    SaveBookmark(tab->url, tab->title);
                }
            }
            return true;

        case Command::CloseOthers:
            CloseOtherTabs();
            return true;

        case Command::CloseTabsRight:
            CloseTabsRight();
            return true;

        case Command::MuteTab:
            if (auto b = ActiveBrowser()) {
                b->GetHost()->SetAudioMuted(!b->GetHost()->IsAudioMuted());
                UpdateWindowTitle();
                RefreshPanelIfVisible();
            }
            return true;

        case Command::CycleSpaces: {
            int next = (active_space_ + 1) % static_cast<int>(spaces_.size());
            SwitchToSpace(next);
            return true;
        }

        case Command::NextSpace:
            if (active_space_ + 1 < static_cast<int>(spaces_.size()))
                SwitchToSpace(active_space_ + 1);
            return true;

        case Command::PrevSpace:
            if (active_space_ > 0)
                SwitchToSpace(active_space_ - 1);
            return true;

        case Command::PasteAndGo: {
            // Read clipboard via xclip or wl-paste
            std::string clip;
            FILE* p = popen("xclip -selection clipboard -o 2>/dev/null || wl-paste 2>/dev/null", "r");
            if (p) {
                char buf[4096];
                while (fgets(buf, sizeof(buf), p)) clip += buf;
                pclose(p);
            }
            // Trim whitespace
            while (!clip.empty() && (clip.back() == '\n' || clip.back() == '\r'))
                clip.pop_back();
            if (!clip.empty()) {
                // Use the same URL resolution as the URL bar
                if (clip.find("://") == std::string::npos && clip.find('.') != std::string::npos)
                    clip = "https://" + clip;
                else if (clip.find("://") == std::string::npos)
                    clip = "https://www.google.com/search?q=" + clip;
                NavigateTo(clip);
                // Auto-hide overlay after navigating
                if (overlay_bar_.IsVisible()) DismissOverlay();
            }
            return true;
        }

        case Command::FocusUrlBar2:
        case Command::FocusUrlBar: {
            auto* tab = SafeActiveTab();
            if (tab && tab->url.find("data:") != 0)
                overlay_bar_.SetUrl(tab->url);
            else
                overlay_bar_.SetUrl("");
            if (HasActiveTab()) {
                auto& sp = ActiveSpace();
                overlay_bar_.SetTabCount(sp.TabCount(), sp.ActiveIndex());
            }
            overlay_bar_.Activate();
            overlay_bar_.FocusUrlField();
            return true;
        }

        case Command::TogglePanel:
            if (HasActiveTab()) side_panel_.Toggle(ActiveSpace());
            return true;

        case Command::PanelDown:
            if (side_panel_.IsVisible()) { side_panel_.SelectNext(); return true; }
            return false;
        case Command::PanelUp:
            if (side_panel_.IsVisible()) { side_panel_.SelectPrev(); return true; }
            return false;
        case Command::PanelConfirm:
            if (side_panel_.IsVisible()) { side_panel_.Confirm(); return true; }
            return false;
        case Command::PanelDismiss:
            if (side_panel_.IsVisible()) { side_panel_.Hide(); return true; }
            if (overlay_bar_.IsVisible()) { DismissOverlay(); return true; }
            // No panel/overlay visible: stop loading if in progress
            if (auto b = ActiveBrowser()) {
                if (b->IsLoading()) { b->StopLoad(); return true; }
            }
            return false;
        case Command::PanelClose:
            if (side_panel_.IsVisible()) { side_panel_.CloseSelected(); return true; }
            return false;

        case Command::GoBack:
            if (auto b = ActiveBrowser()) {
                if (b->CanGoBack()) b->GoBack();
                else if (active_space_ > 0) SwitchToSpace(active_space_ - 1);
            }
            return true;
        case Command::GoForward:
            if (auto b = ActiveBrowser()) {
                if (b->CanGoForward()) b->GoForward();
                else if (active_space_ + 1 < static_cast<int>(spaces_.size()))
                    SwitchToSpace(active_space_ + 1);
            }
            return true;
        case Command::Reload:
            if (auto b = ActiveBrowser()) b->Reload();
            return true;
        case Command::HardReload:
            if (auto b = ActiveBrowser()) b->ReloadIgnoreCache();
            return true;
        case Command::GoHome:
            if (auto b = ActiveBrowser()) b->GetMainFrame()->LoadURL(NewTabPageHtml());
            return true;

        case Command::ViewSource:
            if (auto b = ActiveBrowser()) {
                std::string url = b->GetMainFrame()->GetURL().ToString();
                if (url.find("view-source:") != 0) AddTab("view-source:" + url);
            }
            return true;

        case Command::Fullscreen:
            // Fullscreen disabled — causes segfault with Alloy style + Wayland overlays.
            // The window manager (Hyprland) handles fullscreen via its own keybindings.
            return true;

        case Command::DevTools:
            if (auto b = ActiveBrowser()) {
                CefWindowInfo wi;
                b->GetHost()->ShowDevTools(wi, handler_, CefBrowserSettings(), CefPoint());
            }
            return true;

        case Command::QuitApp:
            if (window_) window_->Close();
            return true;

        case Command::ZoomIn:
            if (auto b = ActiveBrowser()) b->GetHost()->SetZoomLevel(b->GetHost()->GetZoomLevel() + 0.5);
            return true;
        case Command::ZoomOut:
            if (auto b = ActiveBrowser()) b->GetHost()->SetZoomLevel(b->GetHost()->GetZoomLevel() - 0.5);
            return true;
        case Command::ZoomReset:
            if (auto b = ActiveBrowser()) b->GetHost()->SetZoomLevel(0.0);
            return true;

        default:
            break;
    }
    return false;
}

bool NullWindowDelegate::OnKeyEvent(CefRefPtr<CefWindow>, const CefKeyEvent& event) {
    if (!side_panel_.IsVisible()) return false;
    if (event.type != KEYEVENT_RAWKEYDOWN) return false;
    switch (event.windows_key_code) {
        case 'J': side_panel_.SelectNext(); return true;
        case 'K': side_panel_.SelectPrev(); return true;
        case 0x0D: side_panel_.Confirm();   return true;
        case 0x1B: side_panel_.Hide();      return true;
        case 'D':  side_panel_.CloseSelected(); return true;
        case 'X':  CloseTabsRight(); RefreshPanelIfVisible(); return true;
        case 'C':  side_panel_.CloseSelected(); return true;  // Alt close key
        default: break;
    }
    return false;
}

void NullWindowDelegate::OnWindowBoundsChanged(CefRefPtr<CefWindow>, const CefRect& new_bounds) {
    CEF_REQUIRE_UI_THREAD();
    if (new_bounds.width > 0 && new_bounds.height > 0) {
        overlay_bar_.UpdateBounds(new_bounds.width);
        side_panel_.UpdateBounds(new_bounds.height);
        // Resize the active browser view to match new content bounds
        if (HasActiveTab() && content_) {
            CefRect b = content_->GetBounds();
            ActiveSpace().ActiveTab().view->SetBounds(CefRect(0, 0, b.width, b.height));
        }
    }
}

// --- NullController ---

void NullWindowDelegate::OnTabTitleChanged(CefRefPtr<CefBrowser> browser, const std::string& title) {
    Tab* tab = FindTab(browser);
    if (tab) { tab->title = title; UpdateWindowTitle(); }
}

void NullWindowDelegate::AppendHistory(const std::string& url) {
    if (incognito_) return;
    if (url.empty() || url.find("data:") == 0) return;
    const char* home = getenv("HOME");
    std::string path = std::string(home ? home : "/tmp") + "/.cache/null-browser/history.txt";
    std::ofstream f(path, std::ios::app);
    if (f) f << url << "\n";
    f.close();

    // Rotate if over 1MB
    struct stat st;
    if (stat(path.c_str(), &st) == 0 && st.st_size > 1024 * 1024) {
        std::rename(path.c_str(), (path + ".bak").c_str());
    }
}

void NullWindowDelegate::OnTabAddressChanged(CefRefPtr<CefBrowser> browser, const std::string& url) {
    Tab* tab = FindTab(browser);
    if (!tab) return;
    tab->url = url;
    AppendHistory(url);
    auto* active = SafeActiveTab();
    if (active && active == tab) {
        // Don't show data: URIs (new tab page) in the URL bar
        if (url.find("data:") != 0) {
            overlay_bar_.SetUrl(url);
        } else {
            overlay_bar_.SetUrl("");
        }
    }
}

void NullWindowDelegate::OnTabLoadingChanged(CefRefPtr<CefBrowser> browser, bool is_loading) {
    Tab* tab = FindTab(browser);
    if (tab) tab->loading = is_loading;
    // Update passive bar color — blue while loading, dim when done
    auto* active = SafeActiveTab();
    if (active && active == tab) {
        overlay_bar_.SetLoading(is_loading);
    }
    UpdateWindowTitle();
}

void NullWindowDelegate::NavigateTo(const std::string& url) {
    if (url.find("null://about") == 0) {
        std::string about =
            "data:text/html;charset=utf-8,"
            "<html><head><title>about null</title><style>"
            "body{background:%231a1a1a;color:%23808080;font-family:monospace;"
            "display:flex;align-items:center;justify-content:center;height:100vh;"
            "flex-direction:column;gap:16px;margin:0}"
            "h1{color:%23484848;font-size:2em;letter-spacing:8px;font-weight:200}"
            "p{font-size:.9em}code{color:%236b8aad}"
            "</style></head><body>"
            "<h1>null</h1>"
            "<p>version <code>1.2.0</code></p>"
            "<p>minimal keyboard-driven browser</p>"
            "<p>built on CEF (Chromium Embedded Framework)</p>"
            "</body></html>";
        if (auto* tab = SafeActiveTab()) tab->url = "null://about";
        if (auto b = ActiveBrowser()) b->GetMainFrame()->LoadURL(about);
        return;
    }
    auto* tab = SafeActiveTab();
    if (!tab) return;
    auto b = ActiveBrowser();
    if (b) {
        b->GetMainFrame()->LoadURL(url);
    } else {
        // Browser not ready yet (just created) — defer the URL
        tab->deferred_url = url;
        tab->url = url;
    }
}

void NullWindowDelegate::OpenInNewTab(const std::string& url) {
    AddTab(url);
}

void NullWindowDelegate::DismissOverlay() {
    overlay_bar_.Hide();
    if (HasActiveTab()) ActiveSpace().ActiveTab().view->RequestFocus();
}

void NullWindowDelegate::SelectTab(int index) {
    SwitchToTab(index);
}

void NullWindowDelegate::CloseTabAt(int index) {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (index >= 0 && index < space.TabCount() && space.GetTab(index).pinned)
        return;
    CloseTabInSpace(index);
    RefreshPanelIfVisible();
}

void NullWindowDelegate::DismissPanel() {
    side_panel_.Hide();
    if (HasActiveTab()) ActiveSpace().ActiveTab().view->RequestFocus();
}

void NullWindowDelegate::HandlePopup(CefRefPtr<CefBrowserView> popup_view) {
    AddTabWithView(popup_view);
}

// --- Internal ---

CefRefPtr<CefBrowserView> NullWindowDelegate::CreateBrowserView(const std::string& url) {
    return CefBrowserView::CreateBrowserView(
        handler_, url, CefBrowserSettings(), nullptr, nullptr,
        new NullBrowserViewDelegate(this));
}

void NullWindowDelegate::AddTab(const std::string& url) {
    AddTabWithView(CreateBrowserView(url));
}

void NullWindowDelegate::AddTabWithView(CefRefPtr<CefBrowserView> view) {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();

    // Zero-size all existing views so they don't render
    for (size_t i = 0; i < content_->GetChildViewCount(); ++i)
        content_->GetChildViewAt(static_cast<int>(i))->SetSize(CefSize(0, 0));

    // Add the new view at full content bounds
    if (window_) {
        content_->AddChildView(view);
        CefRect b = content_->GetBounds();
        view->SetBounds(CefRect(0, 0, b.width, b.height));
    }

    Tab tab;
    tab.view = view;
    space.AddTab(std::move(tab));

    view->RequestFocus();
    UpdateWindowTitle();
}

void NullWindowDelegate::CloseCurrentTab() {
    CEF_REQUIRE_UI_THREAD();
    if (!HasActiveTab()) return;
    CloseTabInSpace(ActiveSpace().ActiveIndex());
}

void NullWindowDelegate::CloseTabInSpace(int tab_index) {
    CEF_REQUIRE_UI_THREAD();
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (tab_index < 0 || tab_index >= space.TabCount()) return;

    auto& tab = space.GetTab(tab_index);

    // Save for reopen
    if (!tab.url.empty() && tab.url.find("data:") != 0) {
        closed_tabs_.push_back({tab.url, active_space_});
        if (static_cast<int>(closed_tabs_.size()) > kMaxClosedTabs)
            closed_tabs_.erase(closed_tabs_.begin());
    }

    bool was_active = (tab_index == space.ActiveIndex());

    tab.deferred_url.clear();

    if (window_) content_->RemoveChildView(tab.view);
    if (auto browser = tab.view->GetBrowser())
        browser->GetHost()->CloseBrowser(true);

    space.RemoveTab(tab_index);

    if (space.Empty()) {
        if (spaces_.size() == 1) {
            if (window_) window_->Close();
            return;
        }
        spaces_.erase(spaces_.begin() + active_space_);
        if (active_space_ >= static_cast<int>(spaces_.size()))
            active_space_ = static_cast<int>(spaces_.size()) - 1;
    }

    if (was_active) ShowActiveTab();
    SaveSessionState();
    UpdateWindowTitle();
}

void NullWindowDelegate::ReopenClosedTab() {
    if (closed_tabs_.empty()) return;
    auto closed = closed_tabs_.back();
    closed_tabs_.pop_back();

    // Switch to the space it was in if different
    if (closed.space_index != active_space_ &&
        closed.space_index < static_cast<int>(spaces_.size())) {
        SwitchToSpace(closed.space_index);
    }
    AddTab(closed.url);
}

void NullWindowDelegate::MoveTabToSpace(int target_space) {
    CEF_REQUIRE_UI_THREAD();
    if (!HasActiveTab()) return;
    if (target_space == active_space_) return;

    auto& src = ActiveSpace();
    if (src.TabCount() <= 1) return;  // Don't leave a space empty

    int idx = src.ActiveIndex();
    src.GetTab(idx).view->SetSize(CefSize(0, 0));

    // Ensure target space exists
    while (static_cast<int>(spaces_.size()) <= target_space)
        spaces_.emplace_back();

    Tab moved = src.ExtractTab(idx);
    spaces_[target_space].AddTab(std::move(moved));

    ShowActiveTab();
    UpdateWindowTitle();
}

void NullWindowDelegate::SwitchToSpace(int index) {
    if (index == active_space_ && !spaces_.empty())
        return;

    side_panel_.Hide();
    overlay_bar_.Hide();

    if (active_space_ < static_cast<int>(spaces_.size())) {
        auto& old = spaces_[active_space_];
        if (!old.Empty()) old.ActiveTab().view->SetSize(CefSize(0, 0));
    }

    while (static_cast<int>(spaces_.size()) <= index)
        spaces_.emplace_back();

    active_space_ = index;

    {
        std::string label = "[" + std::to_string(active_space_ + 1);
        if (!ActiveSpace().Name().empty())
            label += ":" + ActiveSpace().Name();
        label += "]";
        overlay_bar_.SetSpaceLabel(label);
    }

    if (ActiveSpace().Empty()) {
        AddTab("about:blank");
        overlay_bar_.Activate();
        overlay_bar_.FocusUrlField();
    } else {
        ShowActiveTab();
    }
    UpdateWindowTitle();
}

void NullWindowDelegate::SwitchToTab(int index) {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (index < 0 || index >= space.TabCount()) return;
    if (index == space.ActiveIndex()) return;
    HideActiveTab();
    space.SetActive(index);
    ShowActiveTab();
    UpdateWindowTitle();
}

void NullWindowDelegate::NextTab() {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (space.TabCount() <= 1) return;
    SwitchToTab((space.ActiveIndex() + 1) % space.TabCount());
}

void NullWindowDelegate::PrevTab() {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (space.TabCount() <= 1) return;
    SwitchToTab((space.ActiveIndex() - 1 + space.TabCount()) % space.TabCount());
}

void NullWindowDelegate::ShowActiveTab() {
    if (!HasActiveTab()) return;
    auto& tab = ActiveSpace().ActiveTab();

    // Zero-size all views, then set the active one to full content bounds
    for (size_t i = 0; i < content_->GetChildViewCount(); ++i)
        content_->GetChildViewAt(static_cast<int>(i))->SetSize(CefSize(0, 0));

    CefRect b = content_->GetBounds();
    tab.view->SetBounds(CefRect(0, 0, b.width, b.height));
    tab.view->RequestFocus();

    // Lazy session restore
    if (!tab.deferred_url.empty()) {
        tab.url = tab.deferred_url;
        if (auto b2 = tab.view->GetBrowser()) {
            b2->GetMainFrame()->LoadURL(tab.deferred_url);
            tab.deferred_url.clear();
        }
    }
}

void NullWindowDelegate::HideActiveTab() {
    if (!HasActiveTab()) return;
    ActiveSpace().ActiveTab().view->SetSize(CefSize(0, 0));
}

bool NullWindowDelegate::HasActiveTab() const {
    if (spaces_.empty()) return false;
    return !spaces_[active_space_].Empty();
}

Tab* NullWindowDelegate::SafeActiveTab() {
    if (!HasActiveTab()) return nullptr;
    return &spaces_[active_space_].ActiveTab();
}

CefRefPtr<CefBrowser> NullWindowDelegate::ActiveBrowser() {
    auto* tab = SafeActiveTab();
    if (!tab) return nullptr;
    return tab->view->GetBrowser();
}

Space& NullWindowDelegate::ActiveSpace() { return spaces_[active_space_]; }

Tab* NullWindowDelegate::FindTab(CefRefPtr<CefBrowser> browser) {
    for (auto& space : spaces_) {
        for (int i = 0; i < space.TabCount(); ++i) {
            auto& tab = space.GetTab(i);
            if (auto b = tab.view->GetBrowser()) {
                if (b->IsSame(browser)) return &tab;
            }
        }
    }
    return nullptr;
}

void NullWindowDelegate::UpdateWindowTitle() {
    if (!window_) return;
    std::string title = "null";
    if (!spaces_.empty()) {
        auto& sp = spaces_[active_space_];
        // Count spaces that have tabs
        int spaces_with_tabs = 0;
        for (const auto& s : spaces_) {
            if (!s.Empty()) spaces_with_tabs++;
        }
        std::string space_label = std::to_string(active_space_ + 1);
        if (spaces_with_tabs > 1)
            space_label += "/" + std::to_string(spaces_with_tabs);
        if (sp.Name().empty())
            title += " [" + space_label + "]";
        else
            title += " [" + space_label + ":" + sp.Name() + "]";
        // Total tab count across all spaces
        int total = 0;
        for (const auto& s : spaces_) total += s.TabCount();
        if (total > 1) title += " (" + std::to_string(total) + " tabs)";
        auto* tab = SafeActiveTab();
        if (tab) {
            if (tab->pinned) title += " [pinned]";
            if (tab->loading) title += " ...";
            if (auto b = tab->view ? tab->view->GetBrowser() : nullptr) {
                if (b->GetHost()->IsAudioMuted())
                    title += " [muted]";
            }
            if (!tab->title.empty() && tab->title.find("data:") != 0) {
                title += " " + tab->title;
            }
        }
    }
    window_->SetTitle(title);

    // Keep space label in overlay bar in sync
    if (!spaces_.empty()) {
        std::string label = "[" + std::to_string(active_space_ + 1);
        if (!ActiveSpace().Name().empty())
            label += ":" + ActiveSpace().Name();
        label += "]";
        overlay_bar_.SetSpaceLabel(label);
    }
}

void NullWindowDelegate::RefreshPanelIfVisible() {
    if (side_panel_.IsVisible() && HasActiveTab()) {
        side_panel_.Show(ActiveSpace());
    }
}

void NullWindowDelegate::SaveBookmark(const std::string& url, const std::string& title) {
    const char* home = getenv("HOME");
    std::string path = std::string(home ? home : "/tmp") + "/.cache/null-browser/bookmarks.txt";

    // Check for duplicate URL
    std::ifstream in(path);
    if (in) {
        std::string line;
        while (std::getline(in, line)) {
            auto tab_pos = line.find('\t');
            std::string existing_url = (tab_pos != std::string::npos)
                ? line.substr(tab_pos + 1) : line;
            if (existing_url == url) return;
        }
    }

    std::ofstream f(path, std::ios::app);
    if (f) f << title << "\t" << url << "\n";
}

void NullWindowDelegate::CloseOtherTabs() {
    if (!HasActiveTab()) return;
    auto& space = ActiveSpace();
    int active = space.ActiveIndex();
    // Close tabs after active (reverse order to maintain indices)
    for (int i = space.TabCount() - 1; i >= 0; --i) {
        if (i == active) continue;
        auto& tab = space.GetTab(i);
        if (tab.pinned) continue;
        if (window_) content_->RemoveChildView(tab.view);
        if (auto browser = tab.view->GetBrowser())
            browser->GetHost()->CloseBrowser(true);
        space.RemoveTab(i);
    }
    // Active index may have shifted
    ShowActiveTab();
    UpdateWindowTitle();
}

void NullWindowDelegate::CloseTabsRight() {
    if (!HasActiveTab()) return;
    auto& space = ActiveSpace();
    int active = space.ActiveIndex();
    for (int i = space.TabCount() - 1; i > active; --i) {
        auto& tab = space.GetTab(i);
        if (tab.pinned) continue;
        if (window_) content_->RemoveChildView(tab.view);
        if (auto browser = tab.view->GetBrowser())
            browser->GetHost()->CloseBrowser(true);
        space.RemoveTab(i);
    }
    UpdateWindowTitle();
    RefreshPanelIfVisible();
}

void NullWindowDelegate::SaveSessionState() {
    if (incognito_) return;
    SessionData data;
    data.active_space = active_space_;
    for (const auto& space : spaces_) {
        SessionData::SpaceData sd;
        sd.active_tab = space.ActiveIndex();
        for (int i = 0; i < space.TabCount(); ++i) {
            const auto& tab = space.GetTab(i);
            if (!tab.url.empty() && tab.url.find("data:") != 0)
                sd.urls.push_back(tab.url);
        }
        sd.name = space.Name();
        if (!sd.urls.empty()) data.spaces.push_back(sd);
    }
    SaveSession(data);
}

void NullWindowDelegate::RestoreSession() {
    // --url flag overrides session
    if (!start_url_.empty()) {
        spaces_.emplace_back();
        AddTab(start_url_);
        return;
    }

    // Skip session restore in incognito
    auto data = incognito_ ? SessionData{} : LoadSession();

    if (data.spaces.empty()) {
        spaces_.emplace_back();
        AddTab(NewTabPageHtml());
        return;
    }

    for (size_t s = 0; s < data.spaces.size(); ++s) {
        spaces_.emplace_back();
        active_space_ = static_cast<int>(s);
        const auto& sd = data.spaces[s];
        if (!sd.name.empty()) spaces_.back().SetName(sd.name);
        for (size_t t = 0; t < sd.urls.size(); ++t) {
            bool is_active = (static_cast<int>(t) == sd.active_tab);
            if (is_active) {
                AddTab(sd.urls[t]);
            } else {
                // Lazy restore: load about:blank, store real URL for later
                AddTab("about:blank");
                ActiveSpace().ActiveTab().deferred_url = sd.urls[t];
                ActiveSpace().ActiveTab().title = sd.urls[t];
            }
        }
        // Set active tab
        if (sd.active_tab >= 0 && sd.active_tab < ActiveSpace().TabCount()) {
            HideActiveTab();
            ActiveSpace().SetActive(sd.active_tab);
        }
    }

    // Ensure every space has a valid active index
    for (auto& sp : spaces_) {
        if (!sp.Empty() && sp.ActiveIndex() < 0)
            sp.SetActive(0);
    }

    // Restore active space — bring correct tab to front
    if (data.active_space >= 0 && data.active_space < static_cast<int>(spaces_.size())) {
        active_space_ = data.active_space;
        ShowActiveTab();
    }

    {
        std::string label = "[" + std::to_string(active_space_ + 1);
        if (!ActiveSpace().Name().empty())
            label += ":" + ActiveSpace().Name();
        label += "]";
        overlay_bar_.SetSpaceLabel(label);
    }
    UpdateWindowTitle();
}

}  // namespace null
