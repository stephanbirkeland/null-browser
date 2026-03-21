#include "browser/handler.h"
#include "browser/controller.h"

#include "include/base/cef_callback.h"
#include "include/cef_app.h"
#include "include/cef_parser.h"
#include "include/views/cef_browser_view.h"
#include "include/views/cef_window.h"
#include "include/wrapper/cef_closure_task.h"
#include "include/wrapper/cef_helpers.h"

#include <sstream>

namespace null {

namespace {
NullHandler* g_instance = nullptr;
}

NullHandler::NullHandler(NullController* controller)
    : controller_(controller) {
    DCHECK(!g_instance);
    g_instance = this;
}

NullHandler::~NullHandler() {
    g_instance = nullptr;
}

NullHandler* NullHandler::GetInstance() {
    return g_instance;
}

// --- CefDisplayHandler ---

void NullHandler::OnTitleChange(CefRefPtr<CefBrowser> browser,
                                const CefString& title) {
    CEF_REQUIRE_UI_THREAD();
    if (controller_) {
        controller_->OnTabTitleChanged(browser, title.ToString());
    }
}

void NullHandler::OnAddressChange(CefRefPtr<CefBrowser> browser,
                                  CefRefPtr<CefFrame> frame,
                                  const CefString& url) {
    CEF_REQUIRE_UI_THREAD();
    if (!frame->IsMain()) return;
    if (controller_) {
        controller_->OnTabAddressChanged(browser, url.ToString());
    }
}

// --- CefLifeSpanHandler ---

void NullHandler::OnAfterCreated(CefRefPtr<CefBrowser> browser) {
    CEF_REQUIRE_UI_THREAD();
    browser_list_.push_back(browser);
}

bool NullHandler::DoClose(CefRefPtr<CefBrowser> browser) {
    CEF_REQUIRE_UI_THREAD();
    if (browser_list_.size() == 1) {
        is_closing_ = true;
    }
    return false;
}

void NullHandler::OnBeforeClose(CefRefPtr<CefBrowser> browser) {
    CEF_REQUIRE_UI_THREAD();
    for (auto it = browser_list_.begin(); it != browser_list_.end(); ++it) {
        if ((*it)->IsSame(browser)) {
            browser_list_.erase(it);
            break;
        }
    }
    if (browser_list_.empty()) {
        CefQuitMessageLoop();
    }
}

// --- CefLoadHandler ---

void NullHandler::OnLoadError(CefRefPtr<CefBrowser> browser,
                              CefRefPtr<CefFrame> frame,
                              ErrorCode errorCode,
                              const CefString& errorText,
                              const CefString& failedUrl) {
    CEF_REQUIRE_UI_THREAD();
    if (errorCode == ERR_ABORTED) return;

    std::string escaped_url = failedUrl.ToString();
    // Simple HTML-escape for the URL in onclick
    for (auto& c : escaped_url) {
        if (c == '"') c = '\'';
    }

    std::stringstream ss;
    ss << "<html><head><style>"
       << "body{background:#1a1a1a;color:#666;font-family:monospace;"
       << "display:flex;align-items:center;justify-content:center;"
       << "height:100vh;margin:0}"
       << ".e{text-align:center}"
       << "h1{color:#555;font-size:1.1em}"
       << "p{font-size:.9em}"
       << "code{color:#6b8aad}"
       << "a{color:#6b8aad;cursor:pointer;text-decoration:underline;"
       << "display:inline-block;margin-top:16px}"
       << "</style></head><body><div class='e'>"
       << "<h1>" << errorText.ToString() << "</h1>"
       << "<p><code>" << failedUrl.ToString() << "</code></p>"
       << "<a onclick=\"location.href='" << escaped_url << "'\">retry</a>"
       << "</div></body></html>";

    frame->LoadURL(CefURIEncode(
        "data:text/html;charset=utf-8," + ss.str(), false));
}

// --- CefKeyboardHandler ---

bool NullHandler::OnPreKeyEvent(CefRefPtr<CefBrowser> /*browser*/,
                                const CefKeyEvent& /*event*/,
                                CefEventHandle /*os_event*/,
                                bool* /*is_keyboard_shortcut*/) {
    // Accelerators handle all our shortcuts via the window delegate.
    // This hook is here as an extension point for future use.
    return false;
}

// --- Shutdown ---

void NullHandler::CloseAllBrowsers(bool force_close) {
    if (!CefCurrentlyOn(TID_UI)) {
        CefPostTask(TID_UI,
            base::BindOnce(&NullHandler::CloseAllBrowsers, this, force_close));
        return;
    }
    for (const auto& browser : browser_list_) {
        browser->GetHost()->CloseBrowser(force_close);
    }
}

}  // namespace null
