//! Small layout helpers shared by every page, so the pages themselves stay
//! about the widgets they show.

use iced::widget::{column, container, rule, scrollable, text};
use iced::{Element, Fill, Font, font};

pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

/// A whole page: a heading, a line saying what it shows, then the content,
/// all inside one vertical scroll area.
pub fn page<'a, Message: 'a>(
    title: &'a str,
    blurb: &'a str,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    scrollable(
        column![
            text(title).size(26).font(BOLD),
            text(blurb).style(text::secondary),
            rule::horizontal(1),
            body.into(),
        ]
        .spacing(12)
        .padding(24),
    )
    .width(Fill)
    .height(Fill)
    .into()
}

/// A titled card. Its background and border come from the active theme.
pub fn section<'a, Message: 'a>(
    title: &'a str,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![text(title).size(16).font(BOLD), body.into()].spacing(12),
    )
    .padding(16)
    .width(Fill)
    .style(container::bordered_box)
    .into()
}

/// A small grey note under a widget, naming what it is or how it was made.
pub fn note<'a, Message: 'a>(words: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(words).size(13).style(text::secondary).into()
}
