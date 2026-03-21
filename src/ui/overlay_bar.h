#ifndef NULL_OVERLAY_BAR_H_
#define NULL_OVERLAY_BAR_H_

#include <string>

#include "include/views/cef_overlay_controller.h"
#include "include/views/cef_panel.h"
#include "include/views/cef_textfield.h"
#include "include/views/cef_window.h"

namespace null {

class NullController;

class OverlayBar {
public:
    void Init(CefRefPtr<CefWindow> window, NullController* controller);
    void Shutdown();

    void Show();
    void Hide();
    void Toggle();
    bool IsVisible() const { return visible_; }

    void SetUrl(const std::string& url);
    void SetSpaceLabel(const std::string& text);
    void SetTabCount(int count, int active);
    void UpdateBounds(int window_width);

    // Give focus to the URL field and select all text.
    void FocusUrlField();

private:
    CefRefPtr<CefOverlayController> overlay_;
    CefRefPtr<CefTextfield> url_field_;
    CefRefPtr<CefTextfield> space_field_;
    CefRefPtr<CefPanel> panel_;
    NullController* controller_ = nullptr;
    bool visible_ = false;
    bool editing_ = false;
};

}  // namespace null

#endif  // NULL_OVERLAY_BAR_H_
