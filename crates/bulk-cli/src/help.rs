//! Colours for `-h` and `--help`, from the colour template like the rest of the
//! output. clap leaves them out when the output isn't a terminal or NO_COLOR is set.

use clap::builder::styling::{Color as Ansi, RgbColor, Style, Styles};
use ratatui::style::Color;

use crate::theme;

fn rgb(c: Color) -> Option<Ansi> {
    match c {
        Color::Rgb(r, g, b) => Some(Ansi::Rgb(RgbColor(r, g, b))),
        _ => None,
    }
}

/// Laid out like cargo's: headings in the template's green, commands and flags in
/// its colour for code. Not the accent, which some templates keep grey.
pub fn styles() -> Styles {
    let t = theme::get();
    let fg = |c| Style::new().fg_color(rgb(c));
    Styles::styled()
        .header(fg(t.ok).bold())
        .usage(fg(t.ok).bold())
        .literal(fg(t.file("code")).bold())
        .placeholder(fg(t.muted))
        .valid(fg(t.ok))
        .invalid(fg(t.warn))
        .error(fg(t.danger).bold())
        .context(fg(t.subtle))
}

/// Where the descriptions start in a two-column help text.
const COLUMN: usize = 22;

/// A help text of a heading and `  example   what it does` lines, styled like
/// clap's own: the heading as a header, the examples as literals.
pub fn table(text: &str) -> String {
    let s = styles();
    let (head, lit) = (*s.get_header(), *s.get_literal());
    text.lines()
        .map(|line| {
            if !line.starts_with(' ') {
                return format!("{head}{line}{head:#}");
            }
            let cut = COLUMN.min(line.len());
            let (left, rest) = line.split_at(cut);
            let example = left.trim();
            if example.is_empty() || !line.is_char_boundary(cut) {
                return line.to_string();
            }
            let pad = &left[2 + example.len()..];
            format!("  {lit}{example}{lit:#}{pad}{rest}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
