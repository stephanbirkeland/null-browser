#ifndef NULL_APP_H_
#define NULL_APP_H_

#include "include/cef_app.h"

namespace null {

class NullApp : public CefApp, public CefBrowserProcessHandler {
public:
    NullApp();

    CefRefPtr<CefBrowserProcessHandler> GetBrowserProcessHandler() override {
        return this;
    }

    void OnContextInitialized() override;
    CefRefPtr<CefClient> GetDefaultClient() override;

private:
    IMPLEMENT_REFCOUNTING(NullApp);
};

}  // namespace null

#endif  // NULL_APP_H_
