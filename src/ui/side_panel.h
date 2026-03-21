#ifndef NULL_SIDE_PANEL_H_
#define NULL_SIDE_PANEL_H_

#include <string>
#include <vector>

#include "include/views/cef_label_button.h"
#include "include/views/cef_overlay_controller.h"
#include "include/views/cef_panel.h"
#include "include/views/cef_scroll_view.h"
#include "include/views/cef_window.h"

namespace null {

class NullController;
class Space;

class SidePanel {
public:
    void Init(CefRefPtr<CefWindow> window, NullController* controller);
    void Shutdown();

    void Show(const Space& space);
    void Hide();
    void Toggle(const Space& space);
    bool IsVisible() const { return visible_; }

    void SelectNext();
    void SelectPrev();
    void Confirm();
    void CloseSelected();

    void RegisterAccelerators();
    void UnregisterAccelerators();
    void UpdateBounds(int window_height);

private:
    void Rebuild(const Space& space);
    void UpdateHighlight();

    CefRefPtr<CefOverlayController> overlay_;
    CefRefPtr<CefPanel> panel_;
    CefRefPtr<CefScrollView> scroll_;
    CefRefPtr<CefWindow> window_;
    NullController* controller_ = nullptr;

    std::vector<CefRefPtr<CefLabelButton>> buttons_;
    int selected_ = 0;
    int active_tab_ = 0;
    int tab_count_ = 0;
    bool visible_ = false;
};

}  // namespace null

#endif  // NULL_SIDE_PANEL_H_
