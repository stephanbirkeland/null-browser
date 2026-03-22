// null-browser v1.2.0 — minimal keyboard-driven browser
#include "app.h"

#include "include/base/cef_logging.h"
#include "include/cef_app.h"
#include "include/cef_command_line.h"

#include <string>
#include <sys/stat.h>

#if defined(CEF_X11)
#include <X11/Xlib.h>

namespace {
int XErrorHandlerImpl(Display* display, XErrorEvent* event) {
    LOG(WARNING) << "X error received: type " << event->type;
    return 0;
}
int XIOErrorHandlerImpl(Display* display) { return 0; }
}  // namespace
#endif

NO_STACK_PROTECTOR
int main(int argc, char* argv[]) {
    CefMainArgs main_args(argc, argv);

    int exit_code = CefExecuteProcess(main_args, nullptr, nullptr);
    if (exit_code >= 0)
        return exit_code;

#if defined(CEF_X11)
    XSetErrorHandler(XErrorHandlerImpl);
    XSetIOErrorHandler(XIOErrorHandlerImpl);
#endif

    // Parse our own flags before CEF
    std::string start_url;
    bool incognito = false;
    for (int i = 1; i < argc; ++i) {
        std::string arg(argv[i]);
        if (arg.substr(0, 6) == "--url=") {
            start_url = arg.substr(6);
        } else if (arg == "--incognito" || arg == "-i") {
            incognito = true;
        }
    }

    CefSettings settings;
    settings.no_sandbox = true;
    CefString(&settings.user_agent_product) = "NullBrowser/1.0";

    const char* home_env = getenv("HOME");
    std::string home = home_env ? home_env : "/tmp";
    std::string cache_path = home + "/.cache/null-browser";
    mkdir(cache_path.c_str(), 0755);

    if (incognito) {
        // In-memory only — no persistent storage
        CefString(&settings.root_cache_path) = "";
        CefString(&settings.cache_path) = "";
    } else {
        CefString(&settings.root_cache_path) = cache_path;
        CefString(&settings.cache_path) = cache_path + "/default";
    }

    // Enable hardware-accelerated video and proprietary codecs
    CefRefPtr<CefCommandLine> command_line = CefCommandLine::CreateCommandLine();
    command_line->InitFromArgv(argc, argv);
    if (!command_line->HasSwitch("disable-gpu")) {
        // These flags enable video playback in CEF
        settings.windowless_rendering_enabled = false;
    }

    CefRefPtr<null::NullApp> app(new null::NullApp);
    app->SetStartUrl(start_url);
    app->SetIncognito(incognito);

    if (!CefInitialize(main_args, settings, app.get(), nullptr))
        return CefGetExitCode();

    CefRunMessageLoop();
    CefShutdown();

    return 0;
}
