#ifndef NULL_HANDLER_H_
#define NULL_HANDLER_H_

#include <list>

#include "include/cef_client.h"

namespace null {

class NullController;

// CefClient implementation. Receives browser events and forwards relevant
// ones to the NullController (window delegate).
class NullHandler : public CefClient,
                    public CefDisplayHandler,
                    public CefLifeSpanHandler,
                    public CefLoadHandler,
                    public CefKeyboardHandler {
public:
    explicit NullHandler(NullController* controller);
    ~NullHandler() override;

    static NullHandler* GetInstance();
    void SetController(NullController* c) { controller_ = c; }

    // CefClient
    CefRefPtr<CefDisplayHandler>  GetDisplayHandler()  override { return this; }
    CefRefPtr<CefLifeSpanHandler> GetLifeSpanHandler() override { return this; }
    CefRefPtr<CefLoadHandler>     GetLoadHandler()     override { return this; }
    CefRefPtr<CefKeyboardHandler> GetKeyboardHandler() override { return this; }

    // CefDisplayHandler
    void OnTitleChange(CefRefPtr<CefBrowser> browser,
                       const CefString& title) override;
    void OnAddressChange(CefRefPtr<CefBrowser> browser,
                         CefRefPtr<CefFrame> frame,
                         const CefString& url) override;

    // CefLifeSpanHandler
    void OnAfterCreated(CefRefPtr<CefBrowser> browser) override;
    bool DoClose(CefRefPtr<CefBrowser> browser) override;
    void OnBeforeClose(CefRefPtr<CefBrowser> browser) override;

    // CefLoadHandler
    void OnLoadError(CefRefPtr<CefBrowser> browser,
                     CefRefPtr<CefFrame> frame,
                     ErrorCode errorCode,
                     const CefString& errorText,
                     const CefString& failedUrl) override;

    // CefKeyboardHandler — not used for accelerators (those go through
    // CefWindowDelegate::OnAccelerator) but kept as extension point.
    bool OnPreKeyEvent(CefRefPtr<CefBrowser> browser,
                       const CefKeyEvent& event,
                       CefEventHandle os_event,
                       bool* is_keyboard_shortcut) override;

    void CloseAllBrowsers(bool force_close);
    bool IsClosing() const { return is_closing_; }

private:
    NullController* controller_;
    std::list<CefRefPtr<CefBrowser>> browser_list_;
    bool is_closing_ = false;

    IMPLEMENT_REFCOUNTING(NullHandler);
    DISALLOW_COPY_AND_ASSIGN(NullHandler);
};

}  // namespace null

#endif  // NULL_HANDLER_H_
