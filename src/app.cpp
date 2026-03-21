#include "app.h"
#include "browser/handler.h"
#include "browser/window.h"

#include "include/views/cef_window.h"
#include "include/wrapper/cef_helpers.h"

namespace null {

NullApp::NullApp() = default;

void NullApp::OnContextInitialized() {
    CEF_REQUIRE_UI_THREAD();

    auto* delegate = new NullWindowDelegate();

    // Pass startup config to the window delegate
    if (!start_url_.empty())
        delegate->SetStartUrl(start_url_);
    if (incognito_)
        delegate->SetIncognito(true);

    CefWindow::CreateTopLevelWindow(delegate);
}

CefRefPtr<CefClient> NullApp::GetDefaultClient() {
    return NullHandler::GetInstance();
}

}  // namespace null
