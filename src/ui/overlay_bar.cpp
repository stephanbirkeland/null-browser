#include "ui/overlay_bar.h"

#include "browser/controller.h"
#include "ui/colors.h"

#include "include/cef_parser.h"
#include "include/views/cef_box_layout.h"
#include "include/views/cef_textfield_delegate.h"


namespace null {

namespace {

// Decides whether input looks like a URL or a search query.
std::string ResolveInput(const std::string& text) {
    // Handle null:// internal pages
    if (text == "about" || text == "null://about") return "null://about";

    // Already has a scheme
    if (text.find("://") != std::string::npos) {
        // Auto-upgrade http to https (except localhost)
        if (text.substr(0, 7) == "http://" &&
            text.find("localhost") == std::string::npos &&
            text.find("127.0.0.1") == std::string::npos) {
            return "https://" + text.substr(7);
        }
        return text;
    }

    // localhost or IP addresses
    if (text.substr(0, 9) == "localhost" || text.substr(0, 4) == "127." ||
        text.substr(0, 8) == "192.168." || text.substr(0, 3) == "10.")
        return "http://" + text;

    // Looks like a domain (has a dot, no spaces before it)
    auto dot = text.find('.');
    auto space = text.find(' ');
    if (dot != std::string::npos && (space == std::string::npos || space > dot))
        return "https://" + text;

    // Otherwise, search
    CefString encoded = CefURIEncode(text, true);
    return "https://www.google.com/search?q=" + encoded.ToString();
}

// Handles Enter (navigate) and Escape (dismiss) in the URL field.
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
                // Ctrl+Enter: append .com if not already a full URL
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

    // Build the bar: [ url_field ]
    panel_ = CefPanel::CreatePanel(nullptr);

    CefBoxLayoutSettings hbox{};
    hbox.horizontal = true;
    hbox.inside_border_horizontal_spacing = 8;
    hbox.inside_border_vertical_spacing = 4;
    hbox.inside_border_insets = CefInsets(2, 8, 2, 8);
    panel_->SetToBoxLayout(hbox);
    panel_->SetBackgroundColor(colors::kOverlayBg);

    // Space indicator (read-only, non-focusable)
    space_field_ = CefTextfield::CreateTextfield(nullptr);
    space_field_->SetText("[1]");
    space_field_->SetReadOnly(true);
    space_field_->SetFontList(colors::kFontSmall);
    space_field_->SetBackgroundColor(colors::kOverlayBg);
    space_field_->SetTextColor(colors::kAccent);
    space_field_->SetSize(CefSize(36, colors::kOverlayHeight - 4));

    panel_->AddChildView(space_field_);

    // URL text field
    url_field_ = CefTextfield::CreateTextfield(new UrlBarDelegate(controller));
    url_field_->SetPlaceholderText("url or search");
    url_field_->SetFontList(colors::kFont);
    url_field_->SetBackgroundColor(colors::kUrlFieldBg);
    url_field_->SetTextColor(colors::kTextBright);
    url_field_->SetPlaceholderTextColor(colors::kTextDim);
    url_field_->SetSelectionBackgroundColor(colors::kAccent);

    panel_->AddChildView(url_field_);

    // Make the text field stretch
    CefRefPtr<CefBoxLayout> layout = panel_->GetLayout()->AsBoxLayout();
    if (layout) {
        layout->SetFlexForView(url_field_, 1);
    }

    // Create overlay — initially hidden
    overlay_ = window->AddOverlayView(panel_, CEF_DOCKING_MODE_CUSTOM, true);

    // Position at top of window
    CefRect bounds = window->GetBounds();
    overlay_->SetBounds(CefRect(0, 0, bounds.width, colors::kOverlayHeight));
    overlay_->SetVisible(false);
    visible_ = false;
}

void OverlayBar::Shutdown() {
    if (overlay_) {
        overlay_->SetVisible(false);
        overlay_->Destroy();
        overlay_ = nullptr;
    }
    url_field_ = nullptr;
    panel_ = nullptr;
    controller_ = nullptr;
}

void OverlayBar::Show() {
    if (!overlay_) return;
    overlay_->SetVisible(true);
    visible_ = true;
}

void OverlayBar::Hide() {
    if (!overlay_) return;
    overlay_->SetVisible(false);
    visible_ = false;
    editing_ = false;
}

void OverlayBar::Toggle() {
    if (visible_) Hide();
    else { Show(); FocusUrlField(); }
}

void OverlayBar::SetUrl(const std::string& url) {
    if (!url_field_) return;
    editing_ = false;
    if (url.find("data:") == 0 || url == "about:blank") {
        url_field_->SetText("");
        return;
    }
    url_field_->SetText(url);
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
    if (!overlay_) return;
    overlay_->SetBounds(CefRect(0, 0, window_width, colors::kOverlayHeight));
}

void OverlayBar::FocusUrlField() {
    if (!url_field_) return;
    editing_ = true;
    url_field_->RequestFocus();
    url_field_->SelectAll(false);
}

}  // namespace null
