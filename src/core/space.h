#ifndef NULL_SPACE_H_
#define NULL_SPACE_H_

#include <vector>

#include "core/tab.h"

namespace null {

class Space {
public:
    // Adds a tab and makes it active. Returns its index.
    int AddTab(Tab tab) {
        tabs_.push_back(std::move(tab));
        active_ = static_cast<int>(tabs_.size()) - 1;
        return active_;
    }

    void RemoveTab(int index) {
        if (index < 0 || index >= TabCount()) return;
        tabs_.erase(tabs_.begin() + index);
        if (active_ >= TabCount()) active_ = TabCount() - 1;
    }

    // Remove and return a tab (for moving between spaces).
    Tab ExtractTab(int index) {
        Tab t = std::move(tabs_[index]);
        tabs_.erase(tabs_.begin() + index);
        if (active_ >= TabCount()) active_ = TabCount() - 1;
        return t;
    }

    Tab&       GetTab(int i)       { return tabs_[i]; }
    const Tab& GetTab(int i) const { return tabs_[i]; }
    Tab&       ActiveTab()         { return tabs_[active_]; }
    const Tab& ActiveTab() const   { return tabs_[active_]; }

    int  ActiveIndex() const { return active_; }
    void SetActive(int i)    { active_ = i; }
    int  TabCount()  const   { return static_cast<int>(tabs_.size()); }
    bool Empty()     const   { return tabs_.empty(); }

    const std::vector<Tab>& Tabs() const { return tabs_; }

private:
    std::vector<Tab> tabs_;
    int active_ = -1;
};

}  // namespace null

#endif  // NULL_SPACE_H_
