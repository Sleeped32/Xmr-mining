use ratatui::{Frame, layout::Rect, style::Style};

use crate::data::{Range, Sample, Series, utc};

use super::{text, theme::*};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CellStyle {
    Braille,
    Ascii,
}

#[derive(PartialEq, Eq)]
pub(crate) struct Plot {
    pub(crate) area: Rect,
    pub(crate) local: bool,
    pub(crate) selected: Option<Sample>,
    pub(crate) segments: Vec<Vec<Sample>>,
    start: u64,
    end: u64,
    step: u128,
}

impl Plot {
    pub(crate) fn ticks(&self) -> Vec<(u16, u128)> {
        let levels: &[u16] = match self.area.height {
            0 => &[],
            1 => &[0],
            2..=4 => &[0, 4],
            5..=7 => &[0, 2, 4],
            _ => &[0, 1, 2, 3, 4],
        };
        levels
            .iter()
            .rev()
            .map(|&level| {
                let row = ((self.area.height.saturating_sub(1) as u32 * u32::from(4 - level) + 2)
                    / 4) as u16;
                (row, self.step * u128::from(level))
            })
            .collect()
    }

    pub(crate) fn project(&self, point: Sample, width: u16, height: u16) -> (i32, i32) {
        (
            self.x_at(point.ts, width),
            self.y_at(u128::from(point.rate.unwrap_or(0)), height),
        )
    }

    pub(crate) fn x_at(&self, ts: u64, width: u16) -> i32 {
        let span = u128::from(self.end.saturating_sub(self.start).max(1));
        let cell = width.checked_div(self.area.width).unwrap_or(0);
        let x = u128::from(cell / 2)
            + u128::from(width.saturating_sub(cell)) * u128::from(ts.saturating_sub(self.start))
                / span;
        x.min(u128::from(width.saturating_sub(cell + 1))) as i32
    }

    pub(crate) fn time_ticks(&self) -> impl Iterator<Item = u64> {
        let divisions: u16 = if self.area.width >= 82 { 4 } else { 2 };
        (0..=divisions).map(move |index| {
            self.start + (self.end - self.start) * u64::from(index) / u64::from(divisions)
        })
    }

    pub(crate) fn time_grid(&self) -> impl Iterator<Item = u64> {
        self.time_ticks()
            .filter(|&at| self.start < at && at < self.end)
    }

    pub(crate) fn y_at(&self, level: u128, height: u16) -> i32 {
        let max = self.step * 4;
        let unit = height.checked_div(self.area.height).unwrap_or(0);
        let center = unit / 2;
        let span = height.saturating_sub(unit);
        let y = u128::from(span) * (max - level.min(max)) / max;
        (u128::from(center) + y).min(u128::from(height.saturating_sub(1))) as i32
    }
}

pub(super) fn draw(
    frame: &mut Frame<'_>,
    area: Rect,
    series: &Series<'_>,
    range: Range,
    selected: Option<Sample>,
    local: bool,
    style: CellStyle,
) -> Option<Plot> {
    if area.height < 3 || area.width < 17 {
        return None;
    }
    let top = scale_step(series) * 4;
    let gutter = (rate_label(top).len() + 2) as u16;
    if area.width <= gutter + 6 {
        return None;
    }
    let time_row = area.bottom() - 1;
    let plot_area = Rect::new(
        area.x + gutter,
        area.y,
        area.width - gutter,
        area.height - 1,
    );
    let mut plot = Plot {
        area: plot_area,
        local,
        selected,
        segments: reduce(series, plot_area.width.saturating_mul(2)),
        start: series.start,
        end: series.end,
        step: top / 4,
    };
    if plot.segments.is_empty() {
        return None;
    }
    plot.selected = plot.selected.filter(|point| point.rate.is_some());
    for (row, value) in plot.ticks() {
        let label = format!(
            "{:>width$}",
            rate_label(value),
            width = usize::from(gutter - 1)
        );
        text(
            frame,
            Rect::new(area.x, area.y + row, gutter - 1, 1),
            label,
            MUTED,
        );
    }
    for at in plot.time_ticks() {
        let label = utc(
            at,
            if range == Range::Day {
                "%d %b %H:%M"
            } else {
                "%d %b"
            },
        );
        let label_width = label.len() as u16;
        let x = plot_area.x
            + (plot.x_at(at, plot_area.width) as u16)
                .saturating_sub(label_width / 2)
                .min(plot_area.width.saturating_sub(label_width));
        text(
            frame,
            Rect::new(x, time_row, label.len() as u16, 1),
            label,
            MUTED,
        );
    }
    draw_cells(frame, &plot, style);
    Some(plot)
}

fn scale_step(series: &Series<'_>) -> u128 {
    let high = series
        .visible()
        .iter()
        .filter_map(|p| p.rate)
        .max()
        .unwrap_or(0);
    if high == 0 {
        return 250;
    }
    let target = u128::from(high).div_ceil(4).max(250);
    let power = 10u128.pow(target.ilog10());
    [1, 2, 4, 5, 10]
        .into_iter()
        .map(|n| n * power)
        .find(|&step| step >= target)
        .unwrap_or(target)
}

pub(super) fn rate_label(hashes: u128) -> String {
    let whole = hashes / 1_000;
    let fraction = hashes % 1_000;
    if fraction == 0 {
        format!("{whole} kH/s")
    } else {
        format!(
            "{whole}.{} kH/s",
            format!("{fraction:03}").trim_end_matches('0')
        )
    }
}

/// Reduce each continuous segment independently, preserving its endpoint and in-bucket extrema.
fn reduce(series: &Series<'_>, buckets: u16) -> Vec<Vec<Sample>> {
    let span = u128::from((series.end - series.start).max(1));
    let bucket = |sample: Sample| u128::from(sample.ts - series.start) * u128::from(buckets) / span;
    let mut segments = Vec::new();
    let mut points = Vec::new();
    let mut group = Vec::new();
    let mut previous: Option<Sample> = None;
    for &sample in series.visible() {
        let gap = previous.is_some_and(|prev| sample.ts.saturating_sub(prev.ts) > series.gap_after);
        if gap || sample.rate.is_none() {
            flush_bucket(&mut points, &mut group);
            if !points.is_empty() {
                segments.push(std::mem::take(&mut points));
            }
            previous = None;
        }
        let Some(_) = sample.rate else { continue };
        if previous.is_some_and(|prev| bucket(prev) != bucket(sample)) {
            flush_bucket(&mut points, &mut group);
        }
        group.push(sample);
        previous = Some(sample);
    }
    flush_bucket(&mut points, &mut group);
    if !points.is_empty() {
        segments.push(points);
    }
    segments
}

fn flush_bucket(points: &mut Vec<Sample>, group: &mut Vec<Sample>) {
    let Some(&first) = group.first() else { return };
    let last = *group.last().unwrap_or(&first);
    let low = *group
        .iter()
        .min_by_key(|point| point.rate)
        .unwrap_or(&first);
    let high = *group
        .iter()
        .max_by_key(|point| point.rate)
        .unwrap_or(&first);
    let mut retained = [first, low, high, last];
    retained.sort_unstable_by_key(|point| point.ts);
    for point in retained {
        if points.last() != Some(&point) {
            points.push(point);
        }
    }
    group.clear();
}

fn draw_cells(frame: &mut Frame<'_>, plot: &Plot, style: CellStyle) {
    let area = plot.area;
    let (sx, sy) = if style == CellStyle::Braille {
        (2, 4)
    } else {
        (1, 1)
    };
    let width = area.width.saturating_mul(sx);
    let height = area.height.saturating_mul(sy);
    let columns = usize::from(area.width);
    let mut pixels = vec![0u8; columns * usize::from(area.height)];
    let points = [[1, 2, 4, 64], [8, 16, 32, 128]];
    let mut mark = |x: i32, y: i32| {
        let (x, y) = (x as usize, y as usize);
        let (sx, sy) = (usize::from(sx), usize::from(sy));
        pixels[y / sy * columns + x / sx] |= points[x % sx][y % sy];
    };
    for segment in &plot.segments {
        if let Some(&point) = segment.first() {
            let mut last = plot.project(point, width, height);
            mark(last.0, last.1);
            for &point in &segment[1..] {
                let next = plot.project(point, width, height);
                stroke(last, next, &mut mark);
                last = next;
            }
        }
    }

    let selected = plot.selected.map(|point| {
        let (x, y) = plot.project(point, width, height);
        (x as u16 / sx, y as u16 / sy)
    });
    let grid = plot.ticks();
    let buffer = frame.buffer_mut();
    let vertical = plot
        .time_grid()
        .map(|ts| plot.x_at(ts, area.width) as u16)
        .collect::<Vec<_>>();
    for row in 0..area.height {
        let tick = grid.iter().any(|(y, _)| *y == row);
        for column in 0..area.width {
            let cell = &mut buffer[(area.x + column, area.y + row)];
            let dots = pixels[usize::from(row) * columns + usize::from(column)];
            cell.set_style(Style::default().bg(INK));
            if selected == Some((column, row)) {
                cell.set_symbol(if style == CellStyle::Ascii {
                    "+"
                } else {
                    "◆"
                })
                .set_fg(TEXT);
            } else if dots != 0 {
                let mut unicode = [0; 4];
                let symbol = if style == CellStyle::Ascii {
                    "*"
                } else {
                    char::from_u32(0x2800 + u32::from(dots))
                        .unwrap_or(' ')
                        .encode_utf8(&mut unicode)
                };
                cell.set_symbol(symbol)
                    .set_fg(if plot.local { CYAN } else { ORANGE });
            } else if selected.is_some_and(|(x, _)| x == column) {
                cell.set_symbol(if style == CellStyle::Ascii {
                    ":"
                } else {
                    "┊"
                })
                .set_fg(MUTED);
            } else if tick {
                cell.set_symbol(if style == CellStyle::Ascii { "." } else { "·" })
                    .set_fg(RULE);
            } else if vertical.contains(&column) {
                cell.set_symbol(if style == CellStyle::Ascii {
                    ":"
                } else {
                    "┆"
                })
                .set_fg(RULE);
            }
        }
    }
}

/// Integer line traversal also used by the raster renderer.
pub(crate) fn stroke(
    (mut x, mut y): (i32, i32),
    (x2, y2): (i32, i32),
    mut plot: impl FnMut(i32, i32),
) {
    let dx = (x2 - x).abs();
    let dy = -(y2 - y).abs();
    let mut error = dx + dy;
    let sx = if x < x2 { 1 } else { -1 };
    let sy = if y < y2 { 1 } else { -1 };
    loop {
        plot(x, y);
        if x == x2 && y == y2 {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;

    #[test]
    fn projection_keeps_a_column_between_the_last_sample_and_the_border() {
        let plot = Plot {
            area: Rect::new(0, 0, 10, 4),
            local: false,
            selected: None,
            segments: Vec::new(),
            start: 0,
            end: 1_000,
            step: 500,
        };
        assert_eq!(plot.x_at(0, 10), 0);
        assert_eq!(plot.x_at(500, 10), 4);
        assert_eq!(
            plot.x_at(1_000, 10),
            8,
            "final sample stays one column clear"
        );
    }

    #[test]
    fn scale_and_bucket_keep_rate_units_spikes_zeroes_and_gaps() {
        let points = [Some(0), Some(14537), Some(2000), None, Some(2500), Some(0)]
            .into_iter()
            .enumerate()
            .map(|(index, rate)| Sample {
                ts: index as u64 * 30_000,
                rate,
                offline: None,
            })
            .collect();
        let series = Series {
            start: 0,
            end: 150_000,
            gap_after: 30_000,
            points: Cow::Owned(points),
        };
        assert_eq!(rate_label(scale_step(&series) * 4), "16 kH/s");
        assert_eq!(rate_label(0), "0 kH/s");
        assert_eq!(rate_label(5_368), "5.368 kH/s");
        let segments = reduce(&series, 1);
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0][1].rate, Some(14537));
        assert_eq!(segments[1].last().unwrap().rate, Some(0));
    }
}
