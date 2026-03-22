#include "ui/overlay_bar.h"

#include "browser/controller.h"
#include "ui/colors.h"

#include "include/cef_parser.h"
#include "include/views/cef_box_layout.h"
#include "include/views/cef_textfield_delegate.h"

namespace null {

namespace {

std::string ResolveInput(const std::string& text) {
    if (text == "about" || text == "null://about") return "null://about";

    if (text.find("://") != std::string::npos) {
        if (text.substr(0, 7) == "http://" &&
            text.find("localhost") == std::string::npos &&
            text.find("127.0.0.1") == std::string::npos) {
            return "https://" + text.substr(7);
        }
        return text;
    }

    if (text.substr(0, 9) == "localhost" || text.substr(0, 4) == "127." ||
        text.substr(0, 8) == "192.168." || text.substr(0, 3) == "10.")
        return "http://" + text;

    auto dot = text.find('.');
    auto space = text.find(' ');
    if (dot != std::string::npos && (space == std::string::npos || space > dot))
        return "https://" + text;

    CefString encoded = CefURIEncode(text, true);
    return "https://www.google.com/search?q=" + encoded.ToString();
}

class UrlBarDelegate : public CefTextfieldDelegate {
public:
    explicit UrlBarDelegate(NullController* c) : controller_(c) {}

    bool OnKeyEvent(CefRefPtr<CefTextfield> textfield,
                    const CefKeyEvent& event) override {
        if (event.type != KEYEVENT_RAWKEYDOWN)
            return false;

        if (event.windows_key_code == 0x0D) {  // Enter
            std::string text = textfield->GetText().ToString();
            if (!text.empty()) {
                if ((event.modifiers & EVENTFLAG_CONTROL_DOWN) &&
                    text.find("://") == std::string::npos &&
                    text.find('.') == std::string::npos) {
                    text += ".com";
                }
                text = ResolveInput(text);
                controller_->NavigateTo(text);
            }
            controller_->DismissOverlay();
            return true;
        }

        if (event.windows_key_code == 0x1B) {  // Escape
            controller_->DismissOverlay();
            return true;
        }

        return false;
    }

private:
    NullController* controller_;
    IMPLEMENT_REFCOUNTING(UrlBarDelegate);
};

}  // namespace

void OverlayBar::Init(CefRefPtr<CefWindow> window, NullController* controller) {
    controller_ = controller;
    CefRect bounds = window->GetBounds();
    last_width_ = bounds.width;

    // ─── Passive overlay (always visible, read-only URL display) ───

    passive_panel_ = CefPanel::CreatePanel(nullptr);
    CefBoxLayoutSettings phbox{};
    phbox.horizontal = true;
    phbox.inside_border_insets = CefInsets(1, 12, 1, 12);
    passive_panel_->SetToBoxLayout(phbox);
    passive_panel_->SetBackgroundColor(colors::kPassiveBg);

    passive_field_ = CefTextfield::CreateTextfield(nullptr);
    passive_field_->SetReadOnly(true);
    passive_field_->SetFontList(colors::kFontSmall);
    passive_field_->SetBackgroundColor(0x00000000);  // fully transparent
    passive_field_->SetTextColor(colors::kTextDim);
    passive_field_->SetPlaceholderText("");

    passive_panel_->AddChildView(passive_field_);
    {
        CefRefPtr<CefBoxLayout> layout = passive_panel_->GetLayout()->AsBoxLayout();
        if (layout) layout->SetFlexForView(passive_field_, 1);
    }

    // can_activate=false: clicks pass through to the page
    passive_overlay_ = window->AddOverlayView(
        passive_panel_, CEF_DOCKING_MODE_CUSTOM, false);
    passive_overlay_->SetBounds(
        CefRect(0, 0, last_width_, colors::kPassiveHeight));
    passive_overlay_->SetVisible(true);

    // ─── Active overlay (shown on Ctrl+L, editable search bar) ───

    active_panel_ = CefPanel::CreatePanel(nullptr);
    CefBoxLayoutSettings ahbox{};
    ahbox.horizontal = true;
    ahbox.inside_border_horizontal_spacing = 8;
    ahbox.inside_border_vertical_spacing = 4;
    ahbox.inside_border_insets = CefInsets(2, 8, 2, 8);
    active_panel_->SetToBoxLayout(ahbox);
    active_panel_->SetBackgroundColor(colors::kOverlayBg);

    space_field_ = CefTextfield::CreateTextfield(nullptr);
    space_field_->SetText("[1]");
    space_field_->SetReadOnly(true);
    space_field_->SetFontList(colors::kFontSmall);
    space_field_->SetBackgroundColor(colors::kOverlayBg);
    space_field_->SetTextColor(colors::kAccent);
    space_field_->SetSize(CefSize(36, colors::kOverlayHeight - 4));

    active_panel_->AddChildView(space_field_);

    url_field_ = CefTextfield::CreateTextfield(new UrlBarDelegate(controller));
    url_field_->SetPlaceholderText("url or search");
    url_field_->SetFontList(colors::kFont);
    url_field_->SetBackgroundColor(colors::kUrlFieldBg);
    url_field_->SetTextColor(colors::kTextBright);
    url_field_->SetPlaceholderTextColor(colors::kTextDim);
    url_field_->SetSelectionBackgroundColor(colors::kAccent);

    active_panel_->AddChildView(url_field_);

    {
        CefRefPtr<CefBoxLayout> layout = active_panel_->GetLayout()->AsBoxLayout();
        if (layout) layout->SetFlexForView(url_field_, 1);
    }

    // can_activate=true: captures keyboard for typing
    active_overlay_ = window->AddOverlayView(
        active_panel_, CEF_DOCKING_MODE_CUSTOM, true);
    active_overlay_->SetBounds(
        CefRect(0, 0, last_width_, colors::kOverlayHeight));
    active_overlay_->SetVisible(false);

    active_ = false;
}

void OverlayBar::Shutdown() {
    if (passive_overlay_) {
        passive_overlay_->SetVisible(false);
        passive_overlay_->Destroy();
        passive_overlay_ = nullptr;
    }
    if (active_overlay_) {
        active_overlay_->SetVisible(false);
        active_overlay_->Destroy();
        active_overlay_ = nullptr;
    }
    passive_field_ = nullptr;
    passive_panel_ = nullptr;
    url_field_ = nullptr;
    space_field_ = nullptr;
    active_panel_ = nullptr;
    controller_ = nullptr;
}

void OverlayBar::Activate() {
    if (!active_overlay_) return;
    // Copy current URL to the editable field
    if (url_field_) {
        if (current_url_.find("data:") == 0 || current_url_ == "about:blank")
            url_field_->SetText("");
        else
            url_field_->SetText(current_url_);
    }
    if (passive_overlay_) passive_overlay_->SetVisible(false);
    active_overlay_->SetVisible(true);
    active_ = true;
}

void OverlayBar::Deactivate() {
    if (!active_overlay_) return;
    active_overlay_->SetVisible(false);
    if (passive_overlay_) passive_overlay_->SetVisible(true);
    active_ = false;
}

void OverlayBar::SetUrl(const std::string& url) {
    if (url.find("data:") == 0 || url == "about:blank") {
        current_url_.clear();
        if (passive_field_) passive_field_->SetText("");
        return;
    }
    current_url_ = url;
    // Always update the passive display with security indicator
    if (passive_field_) {
        std::string display;
        if (url.substr(0, 8) == "https://")
            display = url;  // HTTPS — clean display
        else if (url.substr(0, 7) == "http://")
            display = "! " + url;  // HTTP — warning prefix
        else
            display = url;
        passive_field_->SetText(display);
    }
}

void OverlayBar::SetLoading(bool loading) {
    if (passive_field_) {
        passive_field_->SetTextColor(loading ? colors::kAccent : colors::kTextDim);
    }
}

void OverlayBar::SetSpaceLabel(const std::string& text) {
    if (space_field_) space_field_->SetText(text);
}

void OverlayBar::SetTabCount(int count, int active) {
    if (!url_field_) return;
    std::string hint = "url or search";
    if (count > 1) hint += " (" + std::to_string(active + 1) + "/" + std::to_string(count) + ")";
    url_field_->SetPlaceholderText(hint);
}

void OverlayBar::UpdateBounds(int window_width) {
    last_width_ = window_width;
    if (passive_overlay_)
        passive_overlay_->SetBounds(CefRect(0, 0, window_width, colors::kPassiveHeight));
    if (active_overlay_)
        active_overlay_->SetBounds(CefRect(0, 0, window_width, colors::kOverlayHeight));
}

void OverlayBar::FocusUrlField() {
    if (!url_field_) return;
    url_field_->RequestFocus();
    url_field_->SelectAll(false);
}

}  // namespace null
