#ifndef NULL_SPACE_H_
#define NULL_SPACE_H_

#include <cassert>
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

    Tab&       GetTab(int i)       { assert(i >= 0 && i < TabCount()); return tabs_[i]; }
    const Tab& GetTab(int i) const { assert(i >= 0 && i < TabCount()); return tabs_[i]; }
    Tab&       ActiveTab()         { return tabs_[active_]; }
    const Tab& ActiveTab() const   { return tabs_[active_]; }

    int  ActiveIndex() const { return active_; }
    void SetActive(int i)    { active_ = i; }
    int  TabCount()  const   { return static_cast<int>(tabs_.size()); }
    bool Empty()     const   { return tabs_.empty(); }

    void MoveTab(int from, int to) {
        if (from < 0 || from >= TabCount() || to < 0 || to >= TabCount() || from == to)
            return;
        Tab t = std::move(tabs_[from]);
        tabs_.erase(tabs_.begin() + from);
        tabs_.insert(tabs_.begin() + to, std::move(t));
        // Recalculate active: if we moved the active tab, it's at 'to' now
        if (active_ == from) {
            active_ = to;
        } else {
            // Adjust active_ for the shift caused by erase+insert
            if (from < active_ && to >= active_) active_--;
            else if (from > active_ && to <= active_) active_++;
        }
    }

    const std::vector<Tab>& Tabs() const { return tabs_; }

    void SetName(const std::string& n) { name_ = n; }
    const std::string& Name() const { return name_; }

private:
    std::string name_;
    std::vector<Tab> tabs_;
    int active_ = -1;
};

}  // namespace null

#endif  // NULL_SPACE_H_
