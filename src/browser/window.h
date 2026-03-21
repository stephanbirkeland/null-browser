#ifndef NULL_WINDOW_H_
#define NULL_WINDOW_H_

#include <vector>

#include "browser/controller.h"
#include "browser/handler.h"
#include "core/commands.h"
#include "core/space.h"
#include "ui/overlay_bar.h"
#include "ui/side_panel.h"

#include "include/views/cef_browser_view.h"
#include "include/views/cef_browser_view_delegate.h"
#include "include/views/cef_window.h"
#include "include/views/cef_window_delegate.h"

namespace null {

// Handles popup browser views by adding them as tabs.
class NullBrowserViewDelegate : public CefBrowserViewDelegate {
public:
    explicit NullBrowserViewDelegate(NullController* c) : controller_(c) {}

    bool OnPopupBrowserViewCreated(
        CefRefPtr<CefBrowserView> browser_view,
        CefRefPtr<CefBrowserView> popup_browser_view,
        bool is_devtools) override;

private:
    NullController* controller_;
    IMPLEMENT_REFCOUNTING(NullBrowserViewDelegate);
    DISALLOW_COPY_AND_ASSIGN(NullBrowserViewDelegate);
};

// Main window delegate and application controller.
// Owns spaces, tabs, overlay bar, and side panel.
class NullWindowDelegate : public CefWindowDelegate, public NullController {
public:
    NullWindowDelegate();

    // --- CefWindowDelegate ---
    void OnWindowCreated(CefRefPtr<CefWindow> window) override;
    void OnWindowDestroyed(CefRefPtr<CefWindow> window) override;
    bool CanClose(CefRefPtr<CefWindow> window) override;
    CefSize GetPreferredSize(CefRefPtr<CefView> view) override;
    bool IsFrameless(CefRefPtr<CefWindow> window) override;
    bool OnAccelerator(CefRefPtr<CefWindow> window, int command_id) override;
    bool OnKeyEvent(CefRefPtr<CefWindow> window,
                    const CefKeyEvent& event) override;
    void OnWindowBoundsChanged(CefRefPtr<CefWindow> window,
                               const CefRect& new_bounds) override;

    // --- NullController ---
    void OnTabTitleChanged(CefRefPtr<CefBrowser> browser,
                           const std::string& title) override;
    void OnTabAddressChanged(CefRefPtr<CefBrowser> browser,
                             const std::string& url) override;
    void NavigateTo(const std::string& url) override;
    void OpenInNewTab(const std::string& url) override;
    void DismissOverlay() override;
    void SelectTab(int index) override;
    void DismissPanel() override;
    void HandlePopup(CefRefPtr<CefBrowserView> popup_view) override;

private:
    void RegisterAccelerators();
    CefRefPtr<CefBrowserView> CreateBrowserView(const std::string& url);
    void AddTab(const std::string& url);
    void AddTabWithView(CefRefPtr<CefBrowserView> view);
    void CloseCurrentTab();
    void SwitchToSpace(int index);
    void SwitchToTab(int index);
    void PrevTab();
    void ShowActiveTab();
    void HideActiveTab();
    bool HasActiveTab() const;
    Tab* SafeActiveTab();
    CefBrowser* ActiveBrowser();
    Space& ActiveSpace();
    Tab* FindTab(CefRefPtr<CefBrowser> browser);
    void UpdateWindowTitle();

    CefRefPtr<CefWindow> window_;
    CefRefPtr<NullHandler> handler_;

    std::vector<Space> spaces_;
    int active_space_ = 0;

    OverlayBar overlay_bar_;
    SidePanel side_panel_;

    IMPLEMENT_REFCOUNTING(NullWindowDelegate);
    DISALLOW_COPY_AND_ASSIGN(NullWindowDelegate);
};

}  // namespace null

#endif  // NULL_WINDOW_H_
