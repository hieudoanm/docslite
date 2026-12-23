//! The Linear-inspired theme, built through rune-kit's palette seed — same
//! palette as the sibling `rune` apps (open.colors, open.deck, open.pad,
//! open.md, open.csv).

use rune::{Color, color::hex};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

pub const ACCENT: &str = "#5e6ad2";
pub const DARK_BG: &str = "#08090a";
pub const DARK_FG: &str = "#f7f8f8";
pub const LIGHT_BG: &str = "#f7f8f8";
pub const LIGHT_FG: &str = "#17181a";

fn color(value: &str, fallback: Color) -> Color {
    hex(value).unwrap_or(fallback)
}

pub fn linear_kit(dark: bool) -> Kit {
    let (bg, fg) = if dark {
        (DARK_BG, DARK_FG)
    } else {
        (LIGHT_BG, LIGHT_FG)
    };
    let seed = PaletteSeed {
        bg: color(bg, Color::BLACK),
        fg: color(fg, Color::WHITE),
        accent: color(ACCENT, Color::WHITE),
    };
    Kit::from_palette_focus(seed, PaletteFocus::Accent)
}
