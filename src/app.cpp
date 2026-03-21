#include "app.h"
#include "browser/handler.h"
#include "browser/window.h"

#include "include/views/cef_window.h"
#include "include/wrapper/cef_helpers.h"

namespace null {

NullApp::NullApp() = default;

void NullApp::OnContextInitialized() {
    CEF_REQUIRE_UI_THREAD();

    // NullWindowDelegate creates the handler and initial browser in
    // OnWindowCreated. Everything is wired up inside the delegate.
    CefWindow::CreateTopLevelWindow(new NullWindowDelegate());
}

CefRefPtr<CefClient> NullApp::GetDefaultClient() {
    return NullHandler::GetInstance();
}

}  // namespace null
