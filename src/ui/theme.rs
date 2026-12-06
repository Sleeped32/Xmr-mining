use ratatui::style::{Color, Modifier, Style};

pub(super) const INK: Color = Color::Rgb(11, 17, 26);
pub(super) const CHROME: Color = Color::Rgb(16, 25, 36);
pub(super) const PANEL: Color = Color::Rgb(18, 29, 42);
pub(super) const STRIPE: Color = Color::Rgb(15, 24, 35);
pub(super) const RULE: Color = Color::Rgb(53, 71, 91);
pub(super) const WARM_RULE: Color = Color::Rgb(137, 84, 58);
pub(super) const TEXT: Color = Color::Rgb(237, 243, 247);
pub(super) const MUTED: Color = Color::Rgb(172, 192, 209);
pub(super) const ORANGE: Color = Color::Rgb(255, 170, 108);
pub(super) const CYAN: Color = Color::Rgb(121, 220, 228);
pub(super) const AMBER: Color = Color::Rgb(255, 211, 137);

pub(super) fn bold(color: Color) -> Style {
    Style::default().fg(color).add_modifier(Modifier::BOLD)
}

pub(super) const GREEN: Color = Color::Rgb(119, 219, 176);
pub(super) const CORAL: Color = Color::Rgb(255, 150, 147);
pub(super) const SELECTED: Color = Color::Rgb(66, 45, 38);
