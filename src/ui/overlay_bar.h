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

    // Switch to active (editable) mode — called by Ctrl+L, Ctrl+T, etc.
    void Activate();
    // Switch back to passive (read-only URL display) — called after Enter/Escape.
    void Deactivate();
    bool IsActive() const { return active_; }

    void SetUrl(const std::string& url);
    void SetLoading(bool loading);
    void SetSpaceLabel(const std::string& text);
    void SetTabCount(int count, int active);
    void UpdateBounds(int window_width);
    void FocusUrlField();

    // Legacy compatibility
    void Show()   { Activate(); }
    void Hide()   { Deactivate(); }
    void Toggle() { if (active_) Deactivate(); else Activate(); }
    bool IsVisible() const { return active_; }

private:
    // Passive overlay — always visible, read-only, non-interactive
    CefRefPtr<CefOverlayController> passive_overlay_;
    CefRefPtr<CefTextfield> passive_field_;
    CefRefPtr<CefPanel> passive_panel_;

    // Active overlay — shown on demand, editable, captures input
    CefRefPtr<CefOverlayController> active_overlay_;
    CefRefPtr<CefTextfield> url_field_;
    CefRefPtr<CefTextfield> space_field_;
    CefRefPtr<CefPanel> active_panel_;

    NullController* controller_ = nullptr;
    bool active_ = false;
    int last_width_ = 1280;
    std::string current_url_;
};

}  // namespace null

#endif  // NULL_OVERLAY_BAR_H_
