#ifndef NULL_WINDOW_H_
#define NULL_WINDOW_H_

#include <string>
#include <vector>

#include "browser/controller.h"
#include "browser/handler.h"
#include "core/commands.h"
#include "core/session.h"
#include "core/space.h"
#include "ui/overlay_bar.h"
#include "ui/side_panel.h"

#include "include/views/cef_browser_view.h"
#include "include/views/cef_panel.h"
#include "include/views/cef_browser_view_delegate.h"
#include "include/views/cef_window.h"
#include "include/views/cef_window_delegate.h"

namespace null {

class NullBrowserViewDelegate : public CefBrowserViewDelegate {
public:
    explicit NullBrowserViewDelegate(NullController* c) : controller_(c) {}

    bool OnPopupBrowserViewCreated(
        CefRefPtr<CefBrowserView> browser_view,
        CefRefPtr<CefBrowserView> popup_browser_view,
        bool is_devtools) override;

    cef_runtime_style_t GetBrowserRuntimeStyle() override {
        return CEF_RUNTIME_STYLE_ALLOY;
    }

private:
    NullController* controller_;
    IMPLEMENT_REFCOUNTING(NullBrowserViewDelegate);
    DISALLOW_COPY_AND_ASSIGN(NullBrowserViewDelegate);
};

class NullWindowDelegate : public CefWindowDelegate, public NullController {
public:
    NullWindowDelegate();

    void SetStartUrl(const std::string& url) { start_url_ = url; }
    void SetIncognito(bool v) { incognito_ = v; }

    // --- CefWindowDelegate ---
    void OnWindowCreated(CefRefPtr<CefWindow> window) override;
    void OnWindowDestroyed(CefRefPtr<CefWindow> window) override;
    bool CanClose(CefRefPtr<CefWindow> window) override;
    CefSize GetPreferredSize(CefRefPtr<CefView> view) override;
    bool IsFrameless(CefRefPtr<CefWindow> window) override;
    cef_runtime_style_t GetWindowRuntimeStyle() override {
        return CEF_RUNTIME_STYLE_ALLOY;
    }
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
    void OnTabLoadingChanged(CefRefPtr<CefBrowser> browser,
                             bool is_loading) override;
    void NavigateTo(const std::string& url) override;
    void OpenInNewTab(const std::string& url) override;
    void DismissOverlay() override;
    void SelectTab(int index) override;
    void CloseTabAt(int index) override;
    void DismissPanel() override;
    void HandlePopup(CefRefPtr<CefBrowserView> popup_view) override;

private:
    static std::string NewTabPageHtml();

    void RegisterAccelerators();
    CefRefPtr<CefBrowserView> CreateBrowserView(const std::string& url);
    void AddTab(const std::string& url);
    void AddTabWithView(CefRefPtr<CefBrowserView> view);
    void CloseCurrentTab();
    void CloseTabInSpace(int tab_index);
    void ReopenClosedTab();
    void MoveTabToSpace(int target_space);
    void SwitchToSpace(int index);
    void SwitchToTab(int index);
    void NextTab();
    void PrevTab();
    void ShowActiveTab();
    void HideActiveTab();
    bool HasActiveTab() const;
    Tab* SafeActiveTab();
    CefRefPtr<CefBrowser> ActiveBrowser();
    Space& ActiveSpace();
    Tab* FindTab(CefRefPtr<CefBrowser> browser);
    void UpdateWindowTitle();
    void RefreshPanelIfVisible();
    void SaveSessionState();
    void RestoreSession();
    void SaveBookmark(const std::string& url, const std::string& title);
    void CloseOtherTabs();
    void CloseTabsRight();
    void AppendHistory(const std::string& url);

    CefRefPtr<CefWindow> window_;
    CefRefPtr<CefPanel> content_;   // Container panel for the active browser view
    CefRefPtr<NullHandler> handler_;

    std::vector<Space> spaces_;
    int active_space_ = 0;

    // Closed tab history for Ctrl+Shift+T
    std::vector<ClosedTab> closed_tabs_;
    static constexpr int kMaxClosedTabs = 20;

    std::string start_url_;
    bool incognito_ = false;

    OverlayBar overlay_bar_;
    SidePanel side_panel_;

    IMPLEMENT_REFCOUNTING(NullWindowDelegate);
    DISALLOW_COPY_AND_ASSIGN(NullWindowDelegate);
};

}  // namespace null

#endif  // NULL_WINDOW_H_
