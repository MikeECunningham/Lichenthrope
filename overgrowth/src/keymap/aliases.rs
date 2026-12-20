//! Overgrowth SDL2 scancodes and config spellings, in registration order.
//! Derived from UserInput/keyTranslator.cpp under Apache 2.0.
//! The same keys can have different SDL names across platforms. Evaluate
//! those names first, then install these explicit, case-sensitive aliases.
use std::ffi::CStr;

pub(super) const CODES: [u32; 240] = [
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52,
    53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76,
    77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99,
    100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118,
    119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 133, 134, 135, 136, 137, 138, 139, 140,
    141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189,
    190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208,
    209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 224, 225, 226, 227, 228, 229,
    230, 231, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271, 272, 273,
    274, 275, 276, 277, 278, 279, 280, 281, 282, 283, 284,
];

pub(super) const ALIASES: &[(&CStr, i32)] = &[
    (c"backspace", 42),   // BACKSPACE
    (c"tab", 43),         // TAB
    (c"clear", 156),      // CLEAR
    (c"return", 40),      // RETURN
    (c"pause", 72),       // PAUSE
    (c"esc", 41),         // ESCAPE
    (c"space", 44),       // SPACE
    (c",", 54),           // COMMA
    (c"-", 45),           // MINUS
    (c".", 55),           // PERIOD
    (c"/", 56),           // SLASH
    (c"0", 39),           // 0
    (c"1", 30),           // 1
    (c"2", 31),           // 2
    (c"3", 32),           // 3
    (c"4", 33),           // 4
    (c"5", 34),           // 5
    (c"6", 35),           // 6
    (c"7", 36),           // 7
    (c"8", 37),           // 8
    (c"9", 38),           // 9
    (c";", 51),           // SEMICOLON
    (c"=", 46),           // EQUALS
    (c"[", 47),           // LEFTBRACKET
    (c"\\", 49),          // BACKSLASH
    (c"]", 48),           // RIGHTBRACKET
    (c"`", 53),           // GRAVE
    (c"a", 4),            // A
    (c"b", 5),            // B
    (c"c", 6),            // C
    (c"d", 7),            // D
    (c"e", 8),            // E
    (c"f", 9),            // F
    (c"g", 10),           // G
    (c"h", 11),           // H
    (c"i", 12),           // I
    (c"j", 13),           // J
    (c"k", 14),           // K
    (c"l", 15),           // L
    (c"m", 16),           // M
    (c"n", 17),           // N
    (c"o", 18),           // O
    (c"p", 19),           // P
    (c"q", 20),           // Q
    (c"r", 21),           // R
    (c"s", 22),           // S
    (c"t", 23),           // T
    (c"u", 24),           // U
    (c"v", 25),           // V
    (c"w", 26),           // W
    (c"x", 27),           // X
    (c"y", 28),           // Y
    (c"z", 29),           // Z
    (c"delete", 76),      // DELETE
    (c"keypad0", 98),     // KP_0
    (c"keypad1", 89),     // KP_1
    (c"keypad2", 90),     // KP_2
    (c"keypad3", 91),     // KP_3
    (c"keypad4", 92),     // KP_4
    (c"keypad5", 93),     // KP_5
    (c"keypad6", 94),     // KP_6
    (c"keypad7", 95),     // KP_7
    (c"keypad8", 96),     // KP_8
    (c"keypad9", 97),     // KP_9
    (c"keypad.", 99),     // KP_PERIOD
    (c"keypad/", 84),     // KP_DIVIDE
    (c"keypad*", 85),     // KP_MULTIPLY
    (c"keypad-", 86),     // KP_MINUS
    (c"keypad+", 87),     // KP_PLUS
    (c"keypadenter", 88), // KP_ENTER
    (c"keypad=", 103),    // KP_EQUALS
    (c"up", 82),          // UP
    (c"down", 81),        // DOWN
    (c"right", 79),       // RIGHT
    (c"left", 80),        // LEFT
    (c"insert", 73),      // INSERT
    (c"home", 74),        // HOME
    (c"end", 77),         // END
    (c"pageup", 75),      // PAGEUP
    (c"pagedown", 78),    // PAGEDOWN
    (c"f1", 58),          // F1
    (c"f2", 59),          // F2
    (c"f3", 60),          // F3
    (c"f4", 61),          // F4
    (c"f5", 62),          // F5
    (c"f6", 63),          // F6
    (c"f7", 64),          // F7
    (c"f8", 65),          // F8
    (c"f9", 66),          // F9
    (c"f10", 67),         // F10
    (c"f11", 68),         // F11
    (c"f12", 69),         // F12
    (c"f13", 104),        // F13
    (c"f14", 105),        // F14
    (c"f15", 106),        // F15
    (c"numlock", 83),     // NUMLOCKCLEAR
    (c"capslock", 57),    // CAPSLOCK
    (c"scrollock", 71),   // SCROLLLOCK
    (c"rshift", 229),     // RSHIFT
    (c"lshift", 225),     // LSHIFT
    (c"rctrl", 228),      // RCTRL
    (c"lctrl", 224),      // LCTRL
    (c"ralt", 230),       // RALT
    (c"lalt", 226),       // LALT
    (c"rgui", 231),       // RGUI
    (c"lgui", 227),       // LGUI
    (c"mode", 257),       // MODE
    (c"help", 117),       // HELP
    (c"print", 70),       // PRINTSCREEN
    (c"sysreq", 154),     // SYSREQ
    (c"menu", 118),       // MENU
    (c"power", 102),      // POWER
];
