//! Plain text, mixed-style text, and Markdown.

use iced::widget::{
    column, container, markdown, rich_text, row, scrollable, span, text,
    text_editor,
};
use iced::{Center, Element, Fill, Font, Right, Theme, color, font};

use crate::ui::{BOLD, note, page, section};

const ITALIC: Font = Font {
    style: font::Style::Italic,
    ..Font::DEFAULT
};

const LIGHT: Font = Font {
    weight: font::Weight::Light,
    ..Font::DEFAULT
};

const NOTES: &str = "# Field notes

Markdown is parsed once, when the text changes, and **drawn with ordinary
widgets**. Edit the left side and watch the right.

- *Italic*, **bold**, ~~struck~~ and `inline code`
- A [link](https://iced.rs) that reports its address when clicked
- Nested lists
  1. first
  2. second

> Quoted text sits in its own block.

| Turbine | Output |
|---------|-------:|
| WT-01   | 2.1 MW |
| WT-02   | 1.8 MW |

```rust
fn main() {
    println!(\"code blocks are highlighted\");
}
```
";

/// What a link in the mixed-style paragraph points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Docs,
    Source,
}

pub struct State {
    source: text_editor::Content,
    parsed: markdown::Content,
    last_link: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            source: text_editor::Content::with_text(NOTES),
            parsed: markdown::Content::parse(NOTES),
            last_link: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
    SpanLink(Link),
    MarkdownLink(markdown::Uri),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => {
                let changed = action.is_edit();
                self.source.perform(action);
                if changed {
                    self.parsed = markdown::Content::parse(&self.source.text());
                }
            }
            Message::SpanLink(link) => {
                self.last_link = Some(match link {
                    Link::Docs => "the \"documentation\" link".to_owned(),
                    Link::Source => "the \"source\" link".to_owned(),
                });
            }
            Message::MarkdownLink(address) => {
                self.last_link = Some(address.to_string());
            }
        }
    }

    pub fn view<'a>(&'a self, theme: &Theme) -> Element<'a, Message> {
        let sizes = row![
            column![
                text("Heading, 30 pixels").size(30).font(BOLD),
                text("Subheading, 20 pixels").size(20),
                text("Body text at the default size of 16 pixels."),
                text("Small print, 12 pixels").size(12),
            ]
            .spacing(6)
            .width(Fill),
            column![
                text("Bold").font(BOLD),
                text("Italic").font(ITALIC),
                text("Light").font(LIGHT),
                text("Monospace 0123456789").font(Font::MONOSPACE),
            ]
            .spacing(6)
            .width(Fill),
            column![
                text("Primary").style(text::primary),
                text("Secondary").style(text::secondary),
                text("Success").style(text::success),
                text("Warning").style(text::warning),
                text("Danger").style(text::danger),
                text("A fixed color").color(color!(0xd9538a)),
            ]
            .spacing(6)
            .width(Fill),
        ]
        .spacing(20);

        let long = "A long sentence wraps at word boundaries by default, and \
                    it can be aligned to the left, the middle or the right of \
                    the space it is given.";

        let alignment = row![
            boxed(text(long).width(Fill)),
            boxed(text(long).width(Fill).center()),
            boxed(text(long).width(Fill).align_x(Right)),
        ]
        .spacing(12);

        let scripts = column![
            text("English, Español, Français, Deutsch, Ελληνικά, Русский"),
            text("日本語   中文   한국어   हिन्दी   العربية   עברית"),
            note(
                "Other scripts are drawn with whichever installed system \
                 font has the glyphs. A script with no installed font \
                 shows as empty boxes."
            ),
        ]
        .spacing(6);

        let mixed = column![
            rich_text![
                span("One paragraph can mix "),
                span("bold").font(BOLD),
                span(", "),
                span("italic").font(ITALIC),
                span(", "),
                span("color").color(color!(0xd9538a)),
                span(", "),
                span("underline").underline(true),
                span(", "),
                span("strikethrough").strikethrough(true),
                span(", "),
                span(" code ")
                    .font(Font::MONOSPACE)
                    .background(color!(0x808080, 0.25)),
                span(" and clickable words: the "),
                span("documentation")
                    .underline(true)
                    .color(theme.palette().primary)
                    .link(Link::Docs),
                span(" and the "),
                span("source")
                    .underline(true)
                    .color(theme.palette().primary)
                    .link(Link::Source),
                span("."),
            ]
            .on_link_click(Message::SpanLink),
            rich_text![
                span("Sizes can be mixed too: "),
                span("small").size(12),
                span(", "),
                span("regular"),
                span(", "),
                span("large").size(24),
                span("."),
            ]
            .on_link_click(Message::SpanLink),
            text(match &self.last_link {
                Some(link) => format!("Last link clicked: {link}"),
                None => "No link clicked yet. Links report a message; \
                         opening a browser is up to the app."
                    .to_owned(),
            })
            .style(text::secondary),
        ]
        .spacing(10);

        let preview = row![
            text_editor(&self.source)
                .on_action(Message::Edit)
                .font(Font::MONOSPACE)
                .size(13)
                .height(380)
                .highlight(
                    "md",
                    if theme.extended_palette().is_dark {
                        iced::highlighter::Theme::Base16Ocean
                    } else {
                        iced::highlighter::Theme::InspiredGitHub
                    },
                ),
            container(scrollable(
                container(
                    markdown::view(self.parsed.items(), theme)
                        .map(Message::MarkdownLink),
                )
                .padding(14),
            ))
            .width(Fill)
            .height(380)
            .style(container::rounded_box),
        ]
        .spacing(12)
        .align_y(Center);

        page(
            "Text",
            "Sizes, weights and colors; paragraphs that mix styles; and \
             Markdown drawn live.",
            column![
                section("Sizes, fonts and theme colors", sizes),
                section("Wrapping and alignment", alignment),
                section("Other scripts", scripts),
                section("Mixed styles in one paragraph", mixed),
                section("Markdown, edited on the left and drawn on the right", preview),
            ]
            .spacing(16),
        )
    }
}

fn boxed<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(10)
        .width(Fill)
        .style(container::rounded_box)
        .into()
}
