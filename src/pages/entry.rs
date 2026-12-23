//! Single-line inputs and the multi-line editor.

use iced::highlighter;
use iced::widget::{
    button, checkbox, column, operation, pick_list, row, text, text_editor,
    text_input,
};
use iced::{Center, Element, Fill, Font, Task, Theme};

use crate::ui::{note, page, section};

const NAME_FIELD: &str = "entry-name";

const SAMPLE: &str = r#"use std::collections::HashMap;

/// Counts how often each word appears.
fn word_counts(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}

fn main() {
    let counts = word_counts("the quick brown fox jumps over the lazy dog");
    println!("{counts:#?}");
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    Toml,
    Json,
    Markdown,
    Plain,
}

impl Language {
    const ALL: [Language; 6] = [
        Language::Rust,
        Language::Python,
        Language::Toml,
        Language::Json,
        Language::Markdown,
        Language::Plain,
    ];

    /// The file extension the highlighter looks the syntax up by.
    fn token(self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::Python => "py",
            Language::Toml => "toml",
            Language::Json => "json",
            Language::Markdown => "md",
            Language::Plain => "txt",
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::Toml => "TOML",
            Language::Json => "JSON",
            Language::Markdown => "Markdown",
            Language::Plain => "Plain text",
        })
    }
}

/// Which colors the editor highlights with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Colors {
    /// A dark set on dark app themes, a light set on light ones.
    Automatic,
    Fixed(highlighter::Theme),
}

impl Colors {
    const ALL: [Colors; 6] = [
        Colors::Automatic,
        Colors::Fixed(highlighter::Theme::InspiredGitHub),
        Colors::Fixed(highlighter::Theme::SolarizedDark),
        Colors::Fixed(highlighter::Theme::Base16Mocha),
        Colors::Fixed(highlighter::Theme::Base16Ocean),
        Colors::Fixed(highlighter::Theme::Base16Eighties),
    ];
}

impl std::fmt::Display for Colors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Colors::Automatic => f.write_str("Match the app theme"),
            Colors::Fixed(colors) => write!(f, "{colors}"),
        }
    }
}

pub struct State {
    name: String,
    secret: String,
    show_secret: bool,
    entry: String,
    entries: Vec<String>,
    code: text_editor::Content,
    language: Language,
    colors: Colors,
    wrap: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            name: String::new(),
            secret: String::new(),
            show_secret: false,
            entry: String::new(),
            entries: Vec::new(),
            code: text_editor::Content::with_text(SAMPLE),
            language: Language::Rust,
            colors: Colors::Automatic,
            wrap: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Secret(String),
    ShowSecret(bool),
    Entry(String),
    AddEntry,
    ClearEntries,
    FocusName,
    Code(text_editor::Action),
    Language(Language),
    Colors(Colors),
    Wrap(bool),
    ResetCode,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Name(name) => self.name = name,
            Message::Secret(secret) => self.secret = secret,
            Message::ShowSecret(show) => self.show_secret = show,
            Message::Entry(entry) => self.entry = entry,
            Message::AddEntry => {
                let entry = self.entry.trim();
                if !entry.is_empty() {
                    self.entries.push(entry.to_owned());
                    self.entry.clear();
                }
            }
            Message::ClearEntries => self.entries.clear(),
            // Focus is not part of this page's state: the widget keeps it.
            // To change it, the page hands iced an "operation" to run.
            Message::FocusName => return operation::focus(NAME_FIELD),
            Message::Code(action) => self.code.perform(action),
            Message::Language(language) => self.language = language,
            Message::Colors(colors) => self.colors = colors,
            Message::Wrap(wrap) => self.wrap = wrap,
            Message::ResetCode => {
                self.code = text_editor::Content::with_text(SAMPLE);
                self.language = Language::Rust;
            }
        }
        Task::none()
    }

    pub fn view(&self, theme: &Theme) -> Element<'_, Message> {
        let inputs = column![
            row![
                column![
                    note("Text input"),
                    text_input("Your name", &self.name)
                        .id(NAME_FIELD)
                        .on_input(Message::Name),
                    text(if self.name.trim().is_empty() {
                        "Hello, whoever you are.".to_owned()
                    } else {
                        format!("Hello, {}.", self.name.trim())
                    }),
                ]
                .spacing(8)
                .width(Fill),
                column![
                    note("Secure input: the characters are hidden"),
                    text_input("A made-up passphrase", &self.secret)
                        .secure(!self.show_secret)
                        .on_input(Message::Secret),
                    row![
                        checkbox(self.show_secret)
                            .label("Show it")
                            .on_toggle(Message::ShowSecret),
                        text!("{} characters", self.secret.chars().count())
                            .style(text::secondary),
                    ]
                    .spacing(16)
                    .align_y(Center),
                ]
                .spacing(8)
                .width(Fill),
            ]
            .spacing(20),
            note("Press Enter to add the line to the list"),
            row![
                text_input("Something to add", &self.entry)
                    .on_input(Message::Entry)
                    .on_submit(Message::AddEntry),
                button("Add").on_press_maybe(
                    (!self.entry.trim().is_empty())
                        .then_some(Message::AddEntry)
                ),
                button("Clear")
                    .style(button::secondary)
                    .on_press_maybe(
                        (!self.entries.is_empty())
                            .then_some(Message::ClearEntries)
                    ),
            ]
            .spacing(10),
            text(if self.entries.is_empty() {
                "Nothing added yet.".to_owned()
            } else {
                self.entries.join("  |  ")
            }),
            row![
                text_input("Disabled: no input handler", "Read only"),
                button("Put the cursor in the name field")
                    .style(button::secondary)
                    .on_press(Message::FocusName),
            ]
            .spacing(10),
        ]
        .spacing(10);

        let cursor = self.code.cursor().position;
        let colors = match self.colors {
            Colors::Fixed(colors) => colors,
            Colors::Automatic if theme.extended_palette().is_dark => {
                highlighter::Theme::Base16Ocean
            }
            Colors::Automatic => highlighter::Theme::InspiredGitHub,
        };

        let editor = column![
            row![
                pick_list(Language::ALL, Some(self.language), Message::Language),
                pick_list(Colors::ALL, Some(self.colors), Message::Colors),
                checkbox(self.wrap)
                    .label("Wrap long lines")
                    .on_toggle(Message::Wrap),
                button("Reset")
                    .style(button::secondary)
                    .on_press(Message::ResetCode),
            ]
            .spacing(12)
            .align_y(Center),
            text_editor(&self.code)
                .placeholder("Type some code")
                .on_action(Message::Code)
                .font(Font::MONOSPACE)
                .size(14)
                .height(330)
                .wrapping(if self.wrap {
                    text::Wrapping::Word
                } else {
                    text::Wrapping::None
                })
                .highlight(self.language.token(), colors),
            text!(
                "{} lines   line {}, column {}{}",
                self.code.line_count(),
                cursor.line + 1,
                cursor.column + 1,
                match self.code.selection() {
                    Some(selection) => format!(
                        "   {} characters selected",
                        selection.chars().count()
                    ),
                    None => String::new(),
                }
            )
            .style(text::secondary),
            note(
                "The code colors come from the highlighter's own five \
                 color sets, not from the app theme. One suits light \
                 backgrounds and four suit dark ones."
            ),
        ]
        .spacing(10);

        page(
            "Text entry",
            "One-line inputs and a multi-line editor with syntax highlighting. \
             Copy, paste, selection and mouse dragging are built in; this \
             version of the editor has no undo.",
            column![
                section("Text input", inputs),
                section("Text editor", editor),
            ]
            .spacing(16),
        )
    }
}
