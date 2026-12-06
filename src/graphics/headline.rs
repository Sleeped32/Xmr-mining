use std::io::{self, Write};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{
        Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    },
};

use crate::ui::Headline;

pub(super) fn paint(output: &mut impl Write, headline: &Headline, scaled: bool) -> io::Result<()> {
    let area = headline.area;
    let blank = " ".repeat(usize::from(area.width));
    queue!(
        output,
        SetAttribute(Attribute::Bold),
        SetForegroundColor(color(headline.foreground)),
        SetBackgroundColor(color(headline.background)),
        MoveTo(area.x, area.y),
        Print(&blank),
        MoveTo(area.x, area.y + 1),
        Print(&blank)
    )?;
    if scaled {
        queue!(output, MoveTo(area.x, area.y))?;
        write!(output, "\x1b]66;s=2;{}\x1b\\", headline.number)?;
        queue!(
            output,
            MoveTo(area.right() - headline.unit.len() as u16, area.y + 1),
            Print(headline.unit)
        )?;
    } else {
        queue!(
            output,
            MoveTo(area.x, area.y + 1),
            Print(format_args!("{} {}", headline.number, headline.unit))
        )?;
    }
    queue!(output, SetAttribute(Attribute::Reset), ResetColor)?;
    output.flush()
}

fn color(color: ratatui::style::Color) -> Color {
    match color {
        ratatui::style::Color::Rgb(r, g, b) => Color::Rgb { r, g, b },
        _ => Color::Reset,
    }
}
