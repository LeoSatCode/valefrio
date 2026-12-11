use bevy::prelude::*;

pub const UI_FONT_PATH: &str = "fonts/FiraSans-Regular.ttf";

pub const WINDOW_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.95);
pub const HEADER_BG: Color = Color::srgb(0.16, 0.11, 0.08);
pub const BORDER_OUTER: Color = Color::srgb(0.35, 0.28, 0.19);
pub const SLOT_BG: Color = Color::srgb(0.06, 0.05, 0.05);
pub const SLOT_HOVER_BG: Color = Color::srgb(0.18, 0.15, 0.12);
pub const SLOT_PRESS_BG: Color = Color::srgb(0.26, 0.2, 0.14);
pub const SLOT_BORDER: Color = Color::srgb(0.24, 0.2, 0.16);
pub const CLOSE_BG: Color = Color::srgb(0.32, 0.12, 0.1);
pub const CLOSE_HOVER_BG: Color = Color::srgb(0.48, 0.16, 0.14);
pub const TEXT_PRIMARY: Color = Color::srgb(0.92, 0.87, 0.77);
pub const TEXT_MUTED: Color = Color::srgb(0.56, 0.51, 0.45);
pub const TEXT_ACCENT: Color = Color::srgb(0.86, 0.67, 0.34);
pub const CHEST_OUTER_BORDER: Color = Color::srgb(0.28, 0.27, 0.28);
pub const CHEST_INNER_BORDER: Color = Color::srgb(0.28, 0.18, 0.11);
pub const CHEST_HEADER_BG: Color = Color::srgb(0.18, 0.12, 0.08);

pub fn ui_text_font(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}
