#ifndef NULL_COLORS_H_
#define NULL_COLORS_H_

#include "include/internal/cef_types.h"

namespace null::colors {

// ARGB color helpers
constexpr cef_color_t kBackground    = 0xFF1A1A1A;
constexpr cef_color_t kSurface       = 0xFF252525;
constexpr cef_color_t kOverlayBg     = 0xE61E1E1E;  // 90% opacity (active bar)
constexpr cef_color_t kPassiveBg    = 0x30000000;   // ~19% opacity (passive bar)
constexpr cef_color_t kPanelBg       = 0xF0181818;   // 94% opacity
constexpr cef_color_t kText          = 0xFF808080;
constexpr cef_color_t kTextBright    = 0xFFD4D4D4;
constexpr cef_color_t kTextDim       = 0xFF555555;
constexpr cef_color_t kAccent        = 0xFF6B8AAD;
constexpr cef_color_t kHighlight     = 0xFF2A2D2E;
constexpr cef_color_t kBorder        = 0xFF333333;
constexpr cef_color_t kUrlFieldBg    = 0xFF2D2D2D;

constexpr const char kFont[]      = "monospace, 13px";
constexpr const char kFontSmall[] = "monospace, 11px";
constexpr const char kFontLarge[] = "monospace, 15px";

constexpr int kOverlayHeight = 34;       // active (editable) bar
constexpr int kPassiveHeight = 22;       // passive (read-only URL display)
constexpr int kPanelWidth    = 300;

}  // namespace null::colors

#endif  // NULL_COLORS_H_
