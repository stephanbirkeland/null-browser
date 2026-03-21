#include "browser/window.h"

#include "include/cef_app.h"
#include "include/views/cef_fill_layout.h"
#include "include/wrapper/cef_helpers.h"

#include <algorithm>

namespace null {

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

// --- NullWindowDelegate ---

NullWindowDelegate::NullWindowDelegate() {
    handler_ = new NullHandler(this);
}

void NullWindowDelegate::OnWindowCreated(CefRefPtr<CefWindow> window) {
    CEF_REQUIRE_UI_THREAD();
    window_ = window;

    window_->SetToFillLayout();

    // Start with one space, one tab.
    spaces_.emplace_back();
    AddTab("https://www.google.com");

    // Init overlays after content is added.
    overlay_bar_.Init(window_, this);
    side_panel_.Init(window_, this);

    RegisterAccelerators();

    window_->Show();
    window_->Maximize();

    UpdateWindowTitle();
}

void NullWindowDelegate::OnWindowDestroyed(CefRefPtr<CefWindow> window) {
    CEF_REQUIRE_UI_THREAD();
    handler_->SetController(nullptr);
    overlay_bar_.Shutdown();
    side_panel_.Shutdown();
    window_ = nullptr;
}

bool NullWindowDelegate::CanClose(CefRefPtr<CefWindow> /*window*/) {
    return true;
}

CefSize NullWindowDelegate::GetPreferredSize(CefRefPtr<CefView> /*view*/) {
    return CefSize(1280, 800);
}

bool NullWindowDelegate::IsFrameless(CefRefPtr<CefWindow> /*window*/) {
    return true;
}

// --- Accelerators ---

void NullWindowDelegate::RegisterAccelerators() {
    for (const auto& kb : kDefaultBindings) {
        window_->SetAccelerator(
            static_cast<int>(kb.cmd),
            kb.key_code,
            kb.shift, kb.ctrl, kb.alt,
            /*high_priority=*/true);
    }
}

bool NullWindowDelegate::OnAccelerator(CefRefPtr<CefWindow> /*window*/,
                                       int command_id) {
    CEF_REQUIRE_UI_THREAD();
    auto cmd = static_cast<Command>(command_id);

    // Space switching
    if (cmd >= Command::SwitchSpace1 && cmd <= Command::SwitchSpace9) {
        int index = static_cast<int>(cmd) - static_cast<int>(Command::SwitchSpace1);
        SwitchToSpace(index);
        return true;
    }

    switch (cmd) {
        case Command::NewTab:
            AddTab("about:blank");
            overlay_bar_.Show();
            overlay_bar_.FocusUrlField();
            return true;

        case Command::CloseTab:
            CloseCurrentTab();
            return true;

        case Command::PrevTab:
            PrevTab();
            return true;

        case Command::FocusUrlBar:
            overlay_bar_.Toggle();
            if (overlay_bar_.IsVisible()) {
                auto* tab = SafeActiveTab();
                if (tab) overlay_bar_.SetUrl(tab->url);
                overlay_bar_.FocusUrlField();
            }
            return true;

        case Command::TogglePanel:
            if (HasActiveTab()) {
                side_panel_.Toggle(ActiveSpace());
            }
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
            return false;

        case Command::GoBack:
            if (auto* b = ActiveBrowser()) b->GoBack();
            return true;

        case Command::GoForward:
            if (auto* b = ActiveBrowser()) b->GoForward();
            return true;

        case Command::Reload:
            if (auto* b = ActiveBrowser()) b->Reload();
            return true;

        case Command::Fullscreen:
            if (window_) window_->SetFullscreen(!window_->IsFullscreen());
            return true;

        case Command::DevTools:
            if (auto* b = ActiveBrowser()) {
                CefWindowInfo wi;
                b->GetHost()->ShowDevTools(wi, handler_, CefBrowserSettings(), CefPoint());
            }
            return true;

        case Command::FindInPage:
            // TODO: Implement find-in-page UI overlay
            return true;

        case Command::ZoomIn:
            if (auto* b = ActiveBrowser()) {
                double level = b->GetHost()->GetZoomLevel();
                b->GetHost()->SetZoomLevel(level + 0.5);
            }
            return true;

        case Command::ZoomOut:
            if (auto* b = ActiveBrowser()) {
                double level = b->GetHost()->GetZoomLevel();
                b->GetHost()->SetZoomLevel(level - 0.5);
            }
            return true;

        case Command::ZoomReset:
            if (auto* b = ActiveBrowser()) b->GetHost()->SetZoomLevel(0.0);
            return true;

        default:
            break;
    }

    return false;
}

// --- Key events for side panel navigation ---

bool NullWindowDelegate::OnKeyEvent(CefRefPtr<CefWindow> /*window*/,
                                    const CefKeyEvent& event) {
    if (!side_panel_.IsVisible()) return false;
    if (event.type != KEYEVENT_RAWKEYDOWN) return false;

    switch (event.windows_key_code) {
        case 'J': side_panel_.SelectNext(); return true;
        case 'K': side_panel_.SelectPrev(); return true;
        case 0x0D: side_panel_.Confirm();   return true;
        case 0x1B: side_panel_.Hide();      return true;
        default: break;
    }
    return false;
}

void NullWindowDelegate::OnWindowBoundsChanged(CefRefPtr<CefWindow> /*window*/,
                                               const CefRect& new_bounds) {
    CEF_REQUIRE_UI_THREAD();
    overlay_bar_.UpdateBounds(new_bounds.width);
    side_panel_.UpdateBounds(new_bounds.height);
}

// --- NullController implementation ---

void NullWindowDelegate::OnTabTitleChanged(CefRefPtr<CefBrowser> browser,
                                           const std::string& title) {
    Tab* tab = FindTab(browser);
    if (tab) {
        tab->title = title;
        UpdateWindowTitle();
    }
}

void NullWindowDelegate::OnTabAddressChanged(CefRefPtr<CefBrowser> browser,
                                             const std::string& url) {
    Tab* tab = FindTab(browser);
    if (!tab) return;
    tab->url = url;
    auto* active = SafeActiveTab();
    if (active && active == tab) {
        overlay_bar_.SetUrl(url);
    }
}

void NullWindowDelegate::NavigateTo(const std::string& url) {
    if (auto* b = ActiveBrowser()) {
        b->GetMainFrame()->LoadURL(url);
    }
}

void NullWindowDelegate::OpenInNewTab(const std::string& url) {
    AddTab(url);
}

void NullWindowDelegate::DismissOverlay() {
    overlay_bar_.Hide();
    if (HasActiveTab()) {
        ActiveSpace().ActiveTab().view->RequestFocus();
    }
}

void NullWindowDelegate::SelectTab(int index) {
    SwitchToTab(index);
}

void NullWindowDelegate::DismissPanel() {
    side_panel_.Hide();
    if (HasActiveTab()) {
        ActiveSpace().ActiveTab().view->RequestFocus();
    }
}

void NullWindowDelegate::HandlePopup(CefRefPtr<CefBrowserView> popup_view) {
    AddTabWithView(popup_view);
}

// --- Internal helpers ---

CefRefPtr<CefBrowserView> NullWindowDelegate::CreateBrowserView(
    const std::string& url) {
    return CefBrowserView::CreateBrowserView(
        handler_, url, CefBrowserSettings(),
        nullptr, nullptr,
        new NullBrowserViewDelegate(this));
}

void NullWindowDelegate::AddTab(const std::string& url) {
    AddTabWithView(CreateBrowserView(url));
}

void NullWindowDelegate::AddTabWithView(CefRefPtr<CefBrowserView> view) {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();

    // Hide the currently active tab
    if (!space.Empty()) {
        space.ActiveTab().view->SetVisible(false);
    }

    if (window_) {
        window_->AddChildView(view);
    }

    Tab tab;
    tab.view = view;
    space.AddTab(std::move(tab));

    UpdateWindowTitle();
}

void NullWindowDelegate::CloseCurrentTab() {
    CEF_REQUIRE_UI_THREAD();
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (space.Empty()) return;

    int idx = space.ActiveIndex();
    auto& tab = space.GetTab(idx);

    // Remove from window
    if (window_) {
        window_->RemoveChildView(tab.view);
    }

    // Close the browser
    if (auto browser = tab.view->GetBrowser()) {
        browser->GetHost()->CloseBrowser(true);
    }

    space.RemoveTab(idx);

    if (space.Empty()) {
        if (spaces_.size() == 1) {
            // Last tab in last space — close the window.
            if (window_) window_->Close();
            return;
        }
        // Remove empty space and switch to neighbor.
        spaces_.erase(spaces_.begin() + active_space_);
        if (active_space_ >= static_cast<int>(spaces_.size())) {
            active_space_ = static_cast<int>(spaces_.size()) - 1;
        }
    }

    ShowActiveTab();
    UpdateWindowTitle();
}

void NullWindowDelegate::SwitchToSpace(int index) {
    if (index == active_space_ && index < static_cast<int>(spaces_.size())) {
        return;
    }

    // Dismiss any open UI
    side_panel_.Hide();
    overlay_bar_.Hide();

    // Hide current active tab
    if (active_space_ < static_cast<int>(spaces_.size())) {
        auto& old = spaces_[active_space_];
        if (!old.Empty()) {
            old.ActiveTab().view->SetVisible(false);
        }
    }

    // Create spaces up to the requested index
    while (static_cast<int>(spaces_.size()) <= index) {
        spaces_.emplace_back();
    }

    active_space_ = index;

    auto& space = ActiveSpace();
    if (space.Empty()) {
        AddTab("about:blank");
        overlay_bar_.Show();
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

void NullWindowDelegate::PrevTab() {
    if (spaces_.empty()) return;
    auto& space = ActiveSpace();
    if (space.TabCount() <= 1) return;
    int prev = (space.ActiveIndex() - 1 + space.TabCount()) % space.TabCount();
    SwitchToTab(prev);
}

void NullWindowDelegate::ShowActiveTab() {
    if (!HasActiveTab()) return;
    ActiveSpace().ActiveTab().view->SetVisible(true);
    ActiveSpace().ActiveTab().view->RequestFocus();
}

void NullWindowDelegate::HideActiveTab() {
    if (!HasActiveTab()) return;
    ActiveSpace().ActiveTab().view->SetVisible(false);
}

bool NullWindowDelegate::HasActiveTab() const {
    if (spaces_.empty()) return false;
    return !spaces_[active_space_].Empty();
}

Tab* NullWindowDelegate::SafeActiveTab() {
    if (!HasActiveTab()) return nullptr;
    return &spaces_[active_space_].ActiveTab();
}

CefBrowser* NullWindowDelegate::ActiveBrowser() {
    auto* tab = SafeActiveTab();
    if (!tab) return nullptr;
    return tab->view->GetBrowser().get();
}

Space& NullWindowDelegate::ActiveSpace() {
    return spaces_[active_space_];
}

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
        title += " [" + std::to_string(active_space_ + 1) + "]";
        auto* tab = SafeActiveTab();
        if (tab && !tab->title.empty()) {
            title += " " + tab->title;
        }
    }
    window_->SetTitle(title);
}

}  // namespace null
