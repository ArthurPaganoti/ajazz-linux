const KEY_NAMES: &[(u16, &str)] = &[
    (0x04, "a"),
    (0x05, "b"),
    (0x06, "c"),
    (0x07, "d"),
    (0x08, "e"),
    (0x09, "f"),
    (0x0A, "g"),
    (0x0B, "h"),
    (0x0C, "i"),
    (0x0D, "j"),
    (0x0E, "k"),
    (0x0F, "l"),
    (0x10, "m"),
    (0x11, "n"),
    (0x12, "o"),
    (0x13, "p"),
    (0x14, "q"),
    (0x15, "r"),
    (0x16, "s"),
    (0x17, "t"),
    (0x18, "u"),
    (0x19, "v"),
    (0x1A, "w"),
    (0x1B, "x"),
    (0x1C, "y"),
    (0x1D, "z"),
    (0x1E, "1"),
    (0x1F, "2"),
    (0x20, "3"),
    (0x21, "4"),
    (0x22, "5"),
    (0x23, "6"),
    (0x24, "7"),
    (0x25, "8"),
    (0x26, "9"),
    (0x27, "0"),
    (0x28, "enter"),
    (0x29, "escape"),
    (0x2A, "backspace"),
    (0x2B, "tab"),
    (0x2C, "space"),
    (0x2D, "minus"),
    (0x2E, "equal"),
    (0x2F, "left-bracket"),
    (0x30, "right-bracket"),
    (0x31, "backslash"),
    (0x32, "non-us-hash"),
    (0x33, "semicolon"),
    (0x34, "quote"),
    (0x35, "grave"),
    (0x36, "comma"),
    (0x37, "period"),
    (0x38, "slash"),
    (0x39, "caps-lock"),
    (0x3A, "f1"),
    (0x3B, "f2"),
    (0x3C, "f3"),
    (0x3D, "f4"),
    (0x3E, "f5"),
    (0x3F, "f6"),
    (0x40, "f7"),
    (0x41, "f8"),
    (0x42, "f9"),
    (0x43, "f10"),
    (0x44, "f11"),
    (0x45, "f12"),
    (0x46, "print-screen"),
    (0x47, "scroll-lock"),
    (0x48, "pause"),
    (0x49, "insert"),
    (0x4A, "home"),
    (0x4B, "page-up"),
    (0x4C, "delete"),
    (0x4D, "end"),
    (0x4E, "page-down"),
    (0x4F, "right"),
    (0x50, "left"),
    (0x51, "down"),
    (0x52, "up"),
    (0x53, "num-lock"),
    (0x54, "keypad-slash"),
    (0x55, "keypad-asterisk"),
    (0x56, "keypad-minus"),
    (0x57, "keypad-plus"),
    (0x58, "keypad-enter"),
    (0x59, "keypad-1"),
    (0x5A, "keypad-2"),
    (0x5B, "keypad-3"),
    (0x5C, "keypad-4"),
    (0x5D, "keypad-5"),
    (0x5E, "keypad-6"),
    (0x5F, "keypad-7"),
    (0x60, "keypad-8"),
    (0x61, "keypad-9"),
    (0x62, "keypad-0"),
    (0x63, "keypad-period"),
    (0x64, "non-us-backslash"),
    (0x65, "menu"),
    (0xE0, "left-control"),
    (0xE1, "left-shift"),
    (0xE2, "left-alt"),
    (0xE3, "left-meta"),
    (0xE4, "right-control"),
    (0xE5, "right-shift"),
    (0xE6, "right-alt"),
    (0xE7, "right-meta"),
];

pub fn key_name(usage: u16) -> Option<&'static str> {
    KEY_NAMES
        .iter()
        .find(|(candidate_usage, _)| *candidate_usage == usage)
        .map(|(_, name)| *name)
}

pub fn key_usage(name: &str) -> Option<u16> {
    let normalized_name = name.trim().to_ascii_lowercase();
    let canonical_name = match normalized_name.as_str() {
        "esc" => "escape",
        "ctrl" | "control" => "left-control",
        "shift" => "left-shift",
        "alt" => "left-alt",
        "win" | "super" | "meta" => "left-meta",
        "del" => "delete",
        "pgup" => "page-up",
        "pgdn" => "page-down",
        "caps" => "caps-lock",
        "return" => "enter",
        other => other,
    };
    KEY_NAMES
        .iter()
        .find(|(_, candidate_name)| *candidate_name == canonical_name)
        .map(|(usage, _)| *usage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_names_and_usages_both_ways() {
        assert_eq!(key_name(0x04), Some("a"));
        assert_eq!(key_usage("A"), Some(0x04));
        assert_eq!(key_usage("esc"), Some(0x29));
        assert_eq!(key_name(0xE1), Some("left-shift"));
        assert_eq!(key_usage("unknown"), None);
    }

    #[test]
    fn names_are_unique() {
        for (index, (_, name)) in KEY_NAMES.iter().enumerate() {
            assert!(
                KEY_NAMES[index + 1..]
                    .iter()
                    .all(|(_, other_name)| other_name != name),
                "duplicate key name {name}"
            );
        }
    }
}
