use gpui::{Hsla, Rgba, rgb};

pub fn window_background() -> Rgba {
    rgb(0x151518)
}

pub fn sidebar_background() -> Rgba {
    rgb(0x1C1C21)
}

pub fn card_background() -> Rgba {
    rgb(0x222228)
}

pub fn border() -> Rgba {
    rgb(0x34343C)
}

pub fn primary_text() -> Rgba {
    rgb(0xEDEDF0)
}

pub fn secondary_text() -> Rgba {
    rgb(0x9A9AA5)
}

pub fn accent() -> Rgba {
    rgb(0x5B82FF)
}

pub fn accent_text() -> Rgba {
    rgb(0xFFFFFF)
}

pub fn selected_row() -> Rgba {
    rgb(0x2C3557)
}

pub fn hover_background() -> Rgba {
    rgb(0x2B2B33)
}

pub fn success() -> Rgba {
    rgb(0x4CC27A)
}

pub fn danger() -> Rgba {
    rgb(0xFF6B6B)
}

pub fn keyboard_plate() -> Rgba {
    rgb(0x0E0E11)
}

pub fn keycap() -> Rgba {
    rgb(0x2E2E35)
}

pub fn keycap_legend() -> Rgba {
    rgb(0xF5F5F7)
}

pub fn keycap_selected_border() -> Hsla {
    rgb(0xFFFFFF).into()
}
