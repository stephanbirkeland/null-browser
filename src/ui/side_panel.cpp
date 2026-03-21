#include "ui/side_panel.h"

#include "browser/controller.h"
#include "core/commands.h"
#include "core/space.h"
#include "ui/colors.h"

#include "include/views/cef_box_layout.h"
#include "include/views/cef_button_delegate.h"
#include "include/views/cef_fill_layout.h"

namespace null {

namespace {

class TabButtonDelegate : public CefButtonDelegate {
public:
    TabButtonDelegate(int index, NullController* ctrl)
        : index_(index), controller_(ctrl) {}

    void OnButtonPressed(CefRefPtr<CefButton> /*button*/) override {
        controller_->SelectTab(index_);
        controller_->DismissPanel();
    }

private:
    int index_;
    NullController* controller_;
    IMPLEMENT_REFCOUNTING(TabButtonDelegate);
};

}  // namespace

void SidePanel::Init(CefRefPtr<CefWindow> window, NullController* controller) {
    controller_ = controller;
    window_ = window;

    // Outer container
    auto outer = CefPanel::CreatePanel(nullptr);
    outer->SetToFillLayout();
    outer->SetBackgroundColor(colors::kPanelBg);

    // Scrollable content
    scroll_ = CefScrollView::CreateScrollView(nullptr);

    panel_ = CefPanel::CreatePanel(nullptr);
    CefBoxLayoutSettings vbox{};
    vbox.horizontal = false;
    vbox.inside_border_insets = CefInsets(4, 0, 4, 0);
    vbox.between_child_spacing = 0;
    panel_->SetToBoxLayout(vbox);
    panel_->SetBackgroundColor(colors::kPanelBg);

    scroll_->SetContentView(panel_);
    outer->AddChildView(scroll_);

    overlay_ = window->AddOverlayView(outer, CEF_DOCKING_MODE_CUSTOM, false);

    CefRect bounds = window->GetBounds();
    overlay_->SetBounds(CefRect(0, 0, colors::kPanelWidth, bounds.height));
    overlay_->SetVisible(false);
    visible_ = false;
}

void SidePanel::Shutdown() {
    if (overlay_) {
        overlay_->SetVisible(false);
        overlay_->Destroy();
        overlay_ = nullptr;
    }
    buttons_.clear();
    panel_ = nullptr;
    scroll_ = nullptr;
    window_ = nullptr;
    controller_ = nullptr;
}

void SidePanel::Show(const Space& space) {
    if (!overlay_) return;
    Rebuild(space);
    RegisterAccelerators();
    overlay_->SetVisible(true);
    visible_ = true;
}

void SidePanel::Hide() {
    if (!overlay_) return;
    UnregisterAccelerators();
    overlay_->SetVisible(false);
    visible_ = false;
}

void SidePanel::Toggle(const Space& space) {
    if (visible_) Hide();
    else Show(space);
}

void SidePanel::RegisterAccelerators() {
    if (!window_) return;
    window_->SetAccelerator(static_cast<int>(Command::PanelDown),
                            'J', false, false, false, true);
    window_->SetAccelerator(static_cast<int>(Command::PanelUp),
                            'K', false, false, false, true);
    window_->SetAccelerator(static_cast<int>(Command::PanelConfirm),
                            vk::kReturn, false, false, false, true);
    window_->SetAccelerator(static_cast<int>(Command::PanelDismiss),
                            vk::kEscape, false, false, false, true);
    window_->SetAccelerator(static_cast<int>(Command::PanelClose),
                            'D', false, false, false, true);
}

void SidePanel::UnregisterAccelerators() {
    if (!window_) return;
    window_->RemoveAccelerator(static_cast<int>(Command::PanelDown));
    window_->RemoveAccelerator(static_cast<int>(Command::PanelUp));
    window_->RemoveAccelerator(static_cast<int>(Command::PanelConfirm));
    window_->RemoveAccelerator(static_cast<int>(Command::PanelDismiss));
    window_->RemoveAccelerator(static_cast<int>(Command::PanelClose));
}

void SidePanel::SelectNext() {
    if (tab_count_ == 0) return;
    selected_ = (selected_ + 1) % tab_count_;
    UpdateHighlight();
}

void SidePanel::SelectPrev() {
    if (tab_count_ == 0) return;
    selected_ = (selected_ - 1 + tab_count_) % tab_count_;
    UpdateHighlight();
}

void SidePanel::Confirm() {
    if (tab_count_ == 0) return;
    controller_->SelectTab(selected_);
    controller_->DismissPanel();
}

void SidePanel::CloseSelected() {
    if (tab_count_ == 0) return;
    int to_close = selected_;
    // Adjust selection before closing
    if (selected_ >= tab_count_ - 1) {
        selected_ = std::max(0, tab_count_ - 2);
    }
    controller_->CloseTabAt(to_close);
    // Panel will be rebuilt by the controller
}

void SidePanel::UpdateBounds(int window_height) {
    if (!overlay_) return;
    overlay_->SetBounds(CefRect(0, 0, colors::kPanelWidth, window_height));
}

void SidePanel::Rebuild(const Space& space) {
    panel_->RemoveAllChildViews();
    buttons_.clear();

    active_tab_ = space.ActiveIndex();
    tab_count_ = space.TabCount();
    if (tab_count_ <= 0) return;
    if (selected_ >= tab_count_) selected_ = std::max(0, tab_count_ - 1);

    // Tab count header
    {
        std::string header = std::to_string(tab_count_) + (tab_count_ == 1 ? " tab" : " tabs");
        auto lbl = CefLabelButton::CreateLabelButton(nullptr, header);
        lbl->SetFontList(colors::kFontSmall);
        lbl->SetInkDropEnabled(false);
        lbl->SetEnabled(false);
        lbl->SetHorizontalAlignment(CEF_HORIZONTAL_ALIGNMENT_LEFT);
        lbl->SetMinimumSize(CefSize(colors::kPanelWidth, 22));
        lbl->SetTextColor(CEF_BUTTON_STATE_DISABLED, colors::kTextDim);
        lbl->SetBackgroundColor(colors::kPanelBg);
        panel_->AddChildView(lbl);
    }

    for (int i = 0; i < tab_count_; ++i) {
        const auto& tab = space.GetTab(i);
        std::string label;
        if (tab.loading) label = "[...] ";
        if (tab.pinned) label += "[*] ";
        // Show muted indicator
        if (tab.view && tab.view->GetBrowser() &&
            tab.view->GetBrowser()->GetHost()->IsAudioMuted())
            label += "[M] ";
        label += tab.title.empty() ? tab.url : tab.title;
        if (label.empty()) label = "(new tab)";
        if (label.size() > 35) label = label.substr(0, 32) + "...";

        auto btn = CefLabelButton::CreateLabelButton(
            new TabButtonDelegate(i, controller_), label);

        btn->SetFontList(colors::kFont);
        btn->SetInkDropEnabled(false);
        btn->SetHorizontalAlignment(CEF_HORIZONTAL_ALIGNMENT_LEFT);
        btn->SetMinimumSize(CefSize(colors::kPanelWidth, 28));
        btn->SetTooltipText(tab.url.empty() ? "(no url)" : tab.url);

        panel_->AddChildView(btn);
        buttons_.push_back(btn);
    }

    // Set preferred size for scroll view content (header + tabs)
    panel_->SetSize(CefSize(colors::kPanelWidth, 22 + tab_count_ * 28 + 8));

    UpdateHighlight();
    panel_->InvalidateLayout();
}

void SidePanel::UpdateHighlight() {
    for (int i = 0; i < static_cast<int>(buttons_.size()); ++i) {
        auto& btn = buttons_[i];
        if (i == selected_) {
            btn->SetBackgroundColor(colors::kHighlight);
            btn->SetTextColor(CEF_BUTTON_STATE_NORMAL, colors::kTextBright);
            btn->SetTextColor(CEF_BUTTON_STATE_HOVERED, colors::kTextBright);
            btn->SetTextColor(CEF_BUTTON_STATE_PRESSED, colors::kTextBright);
        } else if (i == active_tab_) {
            btn->SetBackgroundColor(colors::kSurface);
            btn->SetTextColor(CEF_BUTTON_STATE_NORMAL, colors::kAccent);
            btn->SetTextColor(CEF_BUTTON_STATE_HOVERED, colors::kAccent);
            btn->SetTextColor(CEF_BUTTON_STATE_PRESSED, colors::kAccent);
        } else {
            btn->SetBackgroundColor(colors::kPanelBg);
            btn->SetTextColor(CEF_BUTTON_STATE_NORMAL, colors::kText);
            btn->SetTextColor(CEF_BUTTON_STATE_HOVERED, colors::kTextBright);
            btn->SetTextColor(CEF_BUTTON_STATE_PRESSED, colors::kTextBright);
        }
    }
}

}  // namespace null
