#ifndef NULL_TAB_H_
#define NULL_TAB_H_

#include <string>

#include "include/views/cef_browser_view.h"

namespace null {

struct Tab {
    CefRefPtr<CefBrowserView> view;
    std::string title;
    std::string url;
    bool loading = false;
    bool pinned = false;
};

// Remembers a closed tab for Ctrl+Shift+T restoration.
struct ClosedTab {
    std::string url;
    int space_index;
};

}  // namespace null

#endif  // NULL_TAB_H_
