#include "app.h"

#include "include/base/cef_logging.h"
#include "include/cef_app.h"
#include "include/cef_command_line.h"

#include <string>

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

    // Subprocess check — renderers and GPU processes exit here.
    int exit_code = CefExecuteProcess(main_args, nullptr, nullptr);
    if (exit_code >= 0)
        return exit_code;

#if defined(CEF_X11)
    XSetErrorHandler(XErrorHandlerImpl);
    XSetIOErrorHandler(XIOErrorHandlerImpl);
#endif

    CefSettings settings;
    settings.no_sandbox = true;

    // Persistent cache for profiles (avoids the singleton warning).
    std::string cache_path = std::string(getenv("HOME")) + "/.cache/null-browser";
    CefString(&settings.root_cache_path) = cache_path;
    CefString(&settings.cache_path) = cache_path + "/default";

    CefRefPtr<null::NullApp> app(new null::NullApp);

    if (!CefInitialize(main_args, settings, app.get(), nullptr))
        return CefGetExitCode();

    CefRunMessageLoop();
    CefShutdown();

    return 0;
}
