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

std::string JsStringEscape(const std::string& s) {
    std::string r;
    for (char c : s) {
        if (c == '\\') r += "\\\\";
        else if (c == '"') r += "\\\"";
        else if (c == '\n') r += "\\n";
        else r += c;
    }
    return r;
}

}  // namespace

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

void NullHandler::OnLoadingStateChange(CefRefPtr<CefBrowser> browser,
                                       bool isLoading,
                                       bool /*canGoBack*/,
                                       bool /*canGoForward*/) {
    CEF_REQUIRE_UI_THREAD();
    if (controller_) {
        controller_->OnTabLoadingChanged(browser, isLoading);
    }
}

void NullHandler::OnLoadEnd(CefRefPtr<CefBrowser> browser,
                            CefRefPtr<CefFrame> frame,
                            int /*httpStatusCode*/) {
    if (!frame->IsMain()) return;
    // Inject thin dark scrollbar CSS to match browser aesthetic
    std::string js =
        "if(!document.getElementById('_null_scrollbar')){"
        "var s=document.createElement('style');"
        "s.id='_null_scrollbar';"
        "s.textContent='"
        "::-webkit-scrollbar{width:8px;height:8px}"
        "::-webkit-scrollbar-track{background:#1a1a1a}"
        "::-webkit-scrollbar-thumb{background:#333;border-radius:4px}"
        "::-webkit-scrollbar-thumb:hover{background:#555}"
        "';"
        "document.head.appendChild(s);}";
    frame->ExecuteJavaScript(js, frame->GetURL(), 0);
}

void NullHandler::OnLoadError(CefRefPtr<CefBrowser> browser,
                              CefRefPtr<CefFrame> frame,
                              ErrorCode errorCode,
                              const CefString& errorText,
                              const CefString& failedUrl) {
    CEF_REQUIRE_UI_THREAD();
    if (errorCode == ERR_ABORTED) return;

    // HTML-escape the URL for safe use in href attribute
    std::string escaped_url;
    for (char c : failedUrl.ToString()) {
        if (c == '&') escaped_url += "&amp;";
        else if (c == '"') escaped_url += "&quot;";
        else if (c == '<') escaped_url += "&lt;";
        else if (c == '>') escaped_url += "&gt;";
        else if (c == '\'') escaped_url += "&#39;";
        else escaped_url += c;
    }

    // Friendly heading for SSL certificate errors
    std::string heading = errorText.ToString();
    if (errorCode == -200 || errorCode == -202) {
        heading = "Certificate Error";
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
       << "<h1>" << heading << "</h1>"
       << "<p><code>" << failedUrl.ToString() << "</code></p>"
       << "<a href=\"" << escaped_url << "\">retry</a>"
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

// --- CefLifeSpanHandler: popups ---

bool NullHandler::OnBeforePopup(
    CefRefPtr<CefBrowser> /*browser*/,
    CefRefPtr<CefFrame> /*frame*/,
    int /*popup_id*/,
    const CefString& target_url,
    const CefString& /*target_frame_name*/,
    WindowOpenDisposition /*target_disposition*/,
    bool /*user_gesture*/,
    const CefPopupFeatures& /*popupFeatures*/,
    CefWindowInfo& /*windowInfo*/,
    CefRefPtr<CefClient>& /*client*/,
    CefBrowserSettings& /*settings*/,
    CefRefPtr<CefDictionaryValue>& /*extra_info*/,
    bool* /*no_javascript_access*/) {
    CEF_REQUIRE_UI_THREAD();
    // Intercept all popups and open them as new tabs instead.
    if (controller_ && !target_url.empty()) {
        controller_->OpenInNewTab(target_url.ToString());
    }
    return true;  // Cancel the popup — we opened it as a tab.
}

// --- CefContextMenuHandler ---

void NullHandler::OnBeforeContextMenu(
    CefRefPtr<CefBrowser> /*browser*/,
    CefRefPtr<CefFrame> /*frame*/,
    CefRefPtr<CefContextMenuParams> params,
    CefRefPtr<CefMenuModel> model) {
    CEF_REQUIRE_UI_THREAD();

    // Clear default menu and build our own minimal one.
    model->Clear();

    if (!params->GetLinkUrl().empty()) {
        model->AddItem(MENU_OPEN_LINK_NEW_TAB, "Open link in new tab");
        model->AddItem(MENU_COPY_LINK, "Copy link address");
        model->AddSeparator();
    }

    // Edit commands for text fields
    if (params->GetEditStateFlags() & CM_EDITFLAG_CAN_CUT)
        model->AddItem(MENU_ID_CUT, "Cut");
    if (params->GetEditStateFlags() & CM_EDITFLAG_CAN_COPY)
        model->AddItem(MENU_ID_COPY, "Copy");
    if (params->GetEditStateFlags() & CM_EDITFLAG_CAN_PASTE)
        model->AddItem(MENU_ID_PASTE, "Paste");
    if (params->GetEditStateFlags() & CM_EDITFLAG_CAN_SELECT_ALL)
        model->AddItem(MENU_ID_SELECT_ALL, "Select all");

    // Navigation
    if (params->GetLinkUrl().empty() && !(params->GetEditStateFlags())) {
        model->AddItem(MENU_BACK, "Back");
        model->AddItem(MENU_FORWARD, "Forward");
        model->AddSeparator();
        model->AddItem(MENU_RELOAD, "Reload");
    }
}

bool NullHandler::OnContextMenuCommand(
    CefRefPtr<CefBrowser> browser,
    CefRefPtr<CefFrame> /*frame*/,
    CefRefPtr<CefContextMenuParams> params,
    int command_id,
    EventFlags /*event_flags*/) {
    CEF_REQUIRE_UI_THREAD();

    switch (command_id) {
        case MENU_OPEN_LINK_NEW_TAB:
            if (controller_ && !params->GetLinkUrl().empty()) {
                controller_->OpenInNewTab(params->GetLinkUrl().ToString());
            }
            return true;

        case MENU_COPY_LINK:
            if (!params->GetLinkUrl().empty()) {
                std::string url_str = params->GetLinkUrl().ToString();
                std::string js = "navigator.clipboard.writeText(\"" +
                    JsStringEscape(url_str) + "\")";
                browser->GetMainFrame()->ExecuteJavaScript(
                    js, browser->GetMainFrame()->GetURL(), 0);
            }
            return true;

        case MENU_BACK:
            browser->GoBack();
            return true;
        case MENU_FORWARD:
            browser->GoForward();
            return true;
        case MENU_RELOAD:
            browser->Reload();
            return true;

        default:
            return false;
    }
}

// --- CefPermissionHandler ---

bool NullHandler::OnShowPermissionPrompt(
    CefRefPtr<CefBrowser> /*browser*/,
    uint64_t /*prompt_id*/,
    const CefString& /*requesting_origin*/,
    uint32_t requested_permissions,
    CefRefPtr<CefPermissionPromptCallback> callback) {
    CEF_REQUIRE_UI_THREAD();
    // Block notifications by default, allow other permissions
    if (requested_permissions & CEF_PERMISSION_TYPE_NOTIFICATIONS) {
        callback->Continue(CEF_PERMISSION_RESULT_DENY);
        return true;
    }
    return false;  // Let CEF show default prompt
}

// --- CefDownloadHandler ---

bool NullHandler::OnBeforeDownload(
    CefRefPtr<CefBrowser> /*browser*/,
    CefRefPtr<CefDownloadItem> /*download_item*/,
    const CefString& suggested_name,
    CefRefPtr<CefBeforeDownloadCallback> callback) {
    CEF_REQUIRE_UI_THREAD();
    // Auto-download to ~/Downloads with the suggested filename.
    // Show the system file dialog so user can choose location.
    callback->Continue(suggested_name, true);
    return true;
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
