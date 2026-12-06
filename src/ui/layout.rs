use ratatui::layout::{Constraint, Flex, Layout, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Profile {
    Wide,
    Compact,
    Stacked,
    BelowMinimum,
}

impl Profile {
    pub(crate) fn from_size(width: u16, height: u16) -> Self {
        match (width, height) {
            (128.., 32..) => Self::Wide,
            (104.., 27..) => Self::Compact,
            (64.., 20..) => Self::Stacked,
            _ => Self::BelowMinimum,
        }
    }
}

pub(super) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let [row] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let [column] = Layout::horizontal([Constraint::Length(width.min(area.width))])
        .flex(Flex::Center)
        .areas(row);
    column
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_boundaries_require_both_dimensions() {
        for (size, expected) in [
            ((128, 32), Profile::Wide),
            ((127, 32), Profile::Compact),
            ((128, 31), Profile::Compact),
            ((104, 27), Profile::Compact),
            ((104, 26), Profile::Stacked),
            ((103, 27), Profile::Stacked),
            ((64, 20), Profile::Stacked),
            ((64, 19), Profile::BelowMinimum),
            ((63, 40), Profile::BelowMinimum),
        ] {
            assert_eq!(Profile::from_size(size.0, size.1), expected, "{size:?}");
        }
    }
}
