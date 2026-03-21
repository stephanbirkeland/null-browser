#ifndef NULL_SESSION_H_
#define NULL_SESSION_H_

#include <fstream>
#include <string>
#include <vector>

namespace null {

struct SessionData {
    struct SpaceData {
        std::vector<std::string> urls;
        int active_tab = 0;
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
        f << "space=" << s << " active=" << sp.active_tab << "\n";
        for (const auto& url : sp.urls) {
            f << "url=" << url << "\n";
        }
    }
}

inline SessionData LoadSession() {
    SessionData data;
    std::ifstream f(SessionFilePath());
    if (!f) return data;

    std::string line;
    int current_space = -1;

    while (std::getline(f, line)) {
        if (line.substr(0, 13) == "active_space=") {
            data.active_space = std::stoi(line.substr(13));
        } else if (line.substr(0, 6) == "space=") {
            auto active_pos = line.find(" active=");
            int space_idx = std::stoi(line.substr(6, active_pos - 6));
            int active_tab = 0;
            if (active_pos != std::string::npos)
                active_tab = std::stoi(line.substr(active_pos + 8));

            while (static_cast<int>(data.spaces.size()) <= space_idx)
                data.spaces.emplace_back();
            current_space = space_idx;
            data.spaces[current_space].active_tab = active_tab;
        } else if (line.substr(0, 4) == "url=" && current_space >= 0) {
            std::string url = line.substr(4);
            if (!url.empty() && url.find("data:") != 0)
                data.spaces[current_space].urls.push_back(url);
        }
    }
    return data;
}

}  // namespace null

#endif  // NULL_SESSION_H_
