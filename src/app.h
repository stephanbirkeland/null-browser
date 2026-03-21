#ifndef NULL_APP_H_
#define NULL_APP_H_

#include <string>

#include "include/cef_app.h"

namespace null {

class NullApp : public CefApp, public CefBrowserProcessHandler {
public:
    NullApp();

    void SetStartUrl(const std::string& url) { start_url_ = url; }
    void SetIncognito(bool v) { incognito_ = v; }
    const std::string& StartUrl() const { return start_url_; }
    bool IsIncognito() const { return incognito_; }

    CefRefPtr<CefBrowserProcessHandler> GetBrowserProcessHandler() override {
        return this;
    }

    void OnContextInitialized() override;
    CefRefPtr<CefClient> GetDefaultClient() override;

private:
    std::string start_url_;
    bool incognito_ = false;

    IMPLEMENT_REFCOUNTING(NullApp);
};

}  // namespace null

#endif  // NULL_APP_H_
