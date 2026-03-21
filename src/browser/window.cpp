#include "browser/window.h"

#include "include/cef_app.h"
#include "include/views/cef_fill_layout.h"
#include "include/wrapper/cef_helpers.h"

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

    // Frameless — Hyprland provides the window border.
    // FillLayout so browser views fill the entire window area.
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
    handler_->SetController(nullptr);
    window_ = nullptr;
}

bool NullWindowDelegate::CanClose(CefRefPtr<CefWindow> /*window*/) {
    // Allow close — handler's OnBeforeClose will quit the message loop.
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
                overlay_bar_.SetUrl(ActiveSpace().ActiveTab().url);
                overlay_bar_.FocusUrlField();
            }
            return true;

        case Command::TogglePanel:
            side_panel_.Toggle(ActiveSpace());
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
            if (auto* tab = &ActiveSpace().ActiveTab()) {
                if (auto browser = tab->view->GetBrowser())
                    browser->GoBack();
            }
            return true;

        case Command::GoForward:
            if (auto* tab = &ActiveSpace().ActiveTab()) {
                if (auto browser = tab->view->GetBrowser())
                    browser->GoForward();
            }
            return true;

        case Command::Reload:
            if (auto* tab = &ActiveSpace().ActiveTab()) {
                if (auto browser = tab->view->GetBrowser())
                    browser->Reload();
            }
            return true;

        case Command::Fullscreen:
            if (window_) {
                window_->SetFullscreen(!window_->IsFullscreen());
            }
            return true;

        case Command::DevTools: {
            auto& space = ActiveSpace();
            if (!space.Empty()) {
                if (auto browser = space.ActiveTab().view->GetBrowser()) {
                    CefWindowInfo wi;
                    browser->GetHost()->ShowDevTools(
                        wi, handler_, CefBrowserSettings(), CefPoint());
                }
            }
            return true;
        }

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
        case 0x0D: side_panel_.Confirm();   return true;  // Enter
        case 0x1B: side_panel_.Hide();      return true;  // Escape
        default: break;
    }
    return false;
}

void NullWindowDelegate::OnWindowBoundsChanged(CefRefPtr<CefWindow> /*window*/,
                                               const CefRect& new_bounds) {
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
    if (tab) {
        tab->url = url;
        // Update overlay bar if this is the active tab
        auto& space = ActiveSpace();
        if (!space.Empty() && tab == &space.ActiveTab()) {
            overlay_bar_.SetUrl(url);
        }
    }
}

void NullWindowDelegate::NavigateTo(const std::string& url) {
    auto& space = ActiveSpace();
    if (space.Empty()) return;
    auto browser = space.ActiveTab().view->GetBrowser();
    if (browser) {
        browser->GetMainFrame()->LoadURL(url);
    }
}

void NullWindowDelegate::DismissOverlay() {
    overlay_bar_.Hide();
    // Return focus to the active browser view
    auto& space = ActiveSpace();
    if (!space.Empty()) {
        space.ActiveTab().view->RequestFocus();
    }
}

void NullWindowDelegate::SelectTab(int index) {
    SwitchToTab(index);
}

void NullWindowDelegate::DismissPanel() {
    side_panel_.Hide();
    auto& space = ActiveSpace();
    if (!space.Empty()) {
        space.ActiveTab().view->RequestFocus();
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
    auto& space = ActiveSpace();

    // Hide the currently active tab
    if (!space.Empty()) {
        space.ActiveTab().view->SetVisible(false);
    }

    // Add the new view to the window
    if (window_) {
        window_->AddChildView(view);
    }

    Tab tab;
    tab.view = view;
    space.AddTab(std::move(tab));

    UpdateWindowTitle();
}

void NullWindowDelegate::CloseCurrentTab() {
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
        // If this was the only space, quit.
        if (spaces_.size() == 1) {
            // The handler's OnBeforeClose will quit the message loop.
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
        // New space — create a blank tab
        AddTab("about:blank");
        overlay_bar_.Show();
        overlay_bar_.FocusUrlField();
    } else {
        ShowActiveTab();
    }

    UpdateWindowTitle();
}

void NullWindowDelegate::SwitchToTab(int index) {
    auto& space = ActiveSpace();
    if (index < 0 || index >= space.TabCount()) return;
    if (index == space.ActiveIndex()) return;

    HideActiveTab();
    space.SetActive(index);
    ShowActiveTab();
    UpdateWindowTitle();
}

void NullWindowDelegate::PrevTab() {
    auto& space = ActiveSpace();
    if (space.TabCount() <= 1) return;
    int prev = (space.ActiveIndex() - 1 + space.TabCount()) % space.TabCount();
    SwitchToTab(prev);
}

void NullWindowDelegate::ShowActiveTab() {
    auto& space = ActiveSpace();
    if (space.Empty()) return;
    space.ActiveTab().view->SetVisible(true);
    space.ActiveTab().view->RequestFocus();
}

void NullWindowDelegate::HideActiveTab() {
    auto& space = ActiveSpace();
    if (space.Empty()) return;
    space.ActiveTab().view->SetVisible(false);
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
    auto& space = ActiveSpace();
    std::string title = "null";
    if (!space.Empty()) {
        title += " [" + std::to_string(active_space_ + 1) + "]";
        if (!space.ActiveTab().title.empty()) {
            title += " " + space.ActiveTab().title;
        }
    }
    window_->SetTitle(title);
}

}  // namespace null
