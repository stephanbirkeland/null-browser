#ifndef NULL_CONTROLLER_H_
#define NULL_CONTROLLER_H_

#include <string>

#include "include/cef_browser.h"
#include "include/views/cef_browser_view.h"

namespace null {

// Interface between NullHandler/UI components and the main window controller.
class NullController {
public:
    virtual ~NullController() = default;

    // Browser events (called by NullHandler)
    virtual void OnTabTitleChanged(CefRefPtr<CefBrowser> browser,
                                   const std::string& title) = 0;
    virtual void OnTabAddressChanged(CefRefPtr<CefBrowser> browser,
                                     const std::string& url) = 0;
    virtual void OnTabLoadingChanged(CefRefPtr<CefBrowser> browser,
                                     bool is_loading) = 0;

    // URL bar / navigation actions
    virtual void NavigateTo(const std::string& url) = 0;
    virtual void OpenInNewTab(const std::string& url) = 0;
    virtual void DismissOverlay() = 0;

    // Side panel actions
    virtual void SelectTab(int index) = 0;
    virtual void CloseTabAt(int index) = 0;
    virtual void DismissPanel() = 0;

    // Popup handling (called by BrowserViewDelegate)
    virtual void HandlePopup(CefRefPtr<CefBrowserView> popup_view) = 0;
};

}  // namespace null

#endif  // NULL_CONTROLLER_H_
