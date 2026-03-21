#ifndef NULL_SESSION_H_
#define NULL_SESSION_H_

#include <cstdlib>
#include <fstream>
#include <string>
#include <vector>

namespace null {

struct SessionData {
    struct SpaceData {
        std::vector<std::string> urls;
        int active_tab = 0;
        std::string name;
    };
    std::vector<SpaceData> spaces;
    int active_space = 0;
};

inline std::string SessionFilePath() {
    const char* home = getenv("HOME");
    return std::string(home ? home : "/tmp") + "/.cache/null-browser/session.txt";
}

inline void SaveSession(const SessionData& data) {
    std::ofstream f(SessionFilePath());
    if (!f) return;
    f << "active_space=" << data.active_space << "\n";
    for (size_t s = 0; s < data.spaces.size(); ++s) {
        const auto& sp = data.spaces[s];
        if (sp.urls.empty()) continue;
        f << "space=" << s << " active=" << sp.active_tab;
        if (!sp.name.empty()) f << " name=" << sp.name;
        f << "\n";
        for (const auto& url : sp.urls) {
            f << "url=" << url << "\n";
        }
    }
}

// Safe integer parse — no exceptions, returns 0 on failure.
inline int SafeInt(const std::string& s) {
    if (s.empty()) return 0;
    return std::atoi(s.c_str());
}

inline SessionData LoadSession() {
    SessionData data;
    std::ifstream f(SessionFilePath());
    if (!f) return data;

    std::string line;
    int current_space = -1;

    while (std::getline(f, line)) {
        if (line.size() > 13 && line.substr(0, 13) == "active_space=") {
            data.active_space = SafeInt(line.substr(13));
        } else if (line.size() > 6 && line.substr(0, 6) == "space=") {
            auto active_pos = line.find(" active=");
            int space_idx = 0;
            int active_tab = 0;
            std::string space_name;

            if (active_pos == std::string::npos) {
                space_idx = SafeInt(line.substr(6));
            } else {
                space_idx = SafeInt(line.substr(6, active_pos - 6));
                if (active_pos + 8 >= line.size()) continue;
                auto name_pos = line.find(" name=", active_pos);
                if (name_pos != std::string::npos) {
                    active_tab = SafeInt(line.substr(active_pos + 8, name_pos - active_pos - 8));
                    if (name_pos + 6 >= line.size()) continue;
                    space_name = line.substr(name_pos + 6);
                } else {
                    active_tab = SafeInt(line.substr(active_pos + 8));
                }
            }

            if (space_idx < 0 || space_idx > 99) space_idx = 0;  // sanity bound
            while (static_cast<int>(data.spaces.size()) <= space_idx)
                data.spaces.emplace_back();
            current_space = space_idx;
            data.spaces[current_space].active_tab = active_tab;
            data.spaces[current_space].name = space_name;
        } else if (line.size() > 4 && line.substr(0, 4) == "url=" && current_space >= 0) {
            std::string url = line.substr(4);
            if (!url.empty() && url.find("data:") != 0)
                data.spaces[current_space].urls.push_back(url);
        }
    }
    return data;
}

}  // namespace null

#endif  // NULL_SESSION_H_
