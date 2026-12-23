//! Themes: the built-in ones side by side, the colors inside the active
//! one, and a theme made from six colors of your own.

use iced::theme::{Palette, palette};
use iced::widget::{
    button, checkbox, column, container, progress_bar, row, slider, space,
    text, text_input, themer, toggler,
};
use iced::{Center, Color, Element, Fill, Font, Theme, border};

use crate::ui::{BOLD, note, page, section};

/// Which of the six base colors the sliders are editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Background,
    Text,
    Primary,
    Success,
    Warning,
    Danger,
}

impl Slot {
    const ALL: [Slot; 6] = [
        Slot::Background,
        Slot::Text,
        Slot::Primary,
        Slot::Success,
        Slot::Warning,
        Slot::Danger,
    ];

    fn name(self) -> &'static str {
        match self {
            Slot::Background => "Background",
            Slot::Text => "Text",
            Slot::Primary => "Primary",
            Slot::Success => "Success",
            Slot::Warning => "Warning",
            Slot::Danger => "Danger",
        }
    }

    fn of(self, palette: &Palette) -> Color {
        match self {
            Slot::Background => palette.background,
            Slot::Text => palette.text,
            Slot::Primary => palette.primary,
            Slot::Success => palette.success,
            Slot::Warning => palette.warning,
            Slot::Danger => palette.danger,
        }
    }

    fn of_mut(self, palette: &mut Palette) -> &mut Color {
        match self {
            Slot::Background => &mut palette.background,
            Slot::Text => &mut palette.text,
            Slot::Primary => &mut palette.primary,
            Slot::Success => &mut palette.success,
            Slot::Warning => &mut palette.warning,
            Slot::Danger => &mut palette.danger,
        }
    }
}

/// What the page asks the application to do. The page cannot change the
/// application's theme or zoom itself; it can only say what it would like.
pub enum Action {
    None,
    Use(Theme),
    Zoom(f32),
}

pub struct State {
    custom: Palette,
    editing: Slot,
    hex: String,
    /// True while the application is showing the custom theme, so that
    /// every edit is applied straight away.
    in_use: bool,
}

impl Default for State {
    fn default() -> Self {
        let custom = Palette {
            background: Color::from_rgb8(0x1b, 0x23, 0x30),
            text: Color::from_rgb8(0xe6, 0xea, 0xf0),
            primary: Color::from_rgb8(0x3f, 0xb6, 0xa8),
            success: Color::from_rgb8(0x5c, 0xb8, 0x5c),
            warning: Color::from_rgb8(0xe0, 0xa4, 0x3a),
            danger: Color::from_rgb8(0xe0, 0x5a, 0x5a),
        };

        Self {
            hex: hex(custom.primary),
            custom,
            editing: Slot::Primary,
            in_use: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Pick(Theme),
    Edit(Slot),
    Channel(usize, u8),
    Hex(String),
    StartFrom(Theme),
    UseCustom,
    Zoom(f32),
    /// From the sample widgets, which are only there to be looked at.
    Sample,
}

impl State {
    pub fn custom_theme(&self) -> Theme {
        Theme::custom("Custom", self.custom)
    }

    /// Called by the application when some other theme is chosen.
    pub fn released(&mut self) {
        self.in_use = false;
    }

    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::Pick(theme) => {
                self.in_use = false;
                return Action::Use(theme);
            }
            Message::Edit(slot) => {
                self.editing = slot;
                self.hex = hex(slot.of(&self.custom));
                return Action::None;
            }
            Message::Channel(channel, value) => {
                let mut rgba = self.editing.of(&self.custom).into_rgba8();
                rgba[channel] = value;
                *self.editing.of_mut(&mut self.custom) =
                    Color::from_rgb8(rgba[0], rgba[1], rgba[2]);
                self.hex = hex(self.editing.of(&self.custom));
            }
            Message::Hex(typed) => {
                // Accept the color once it is a complete #rrggbb value.
                if let Some(color) = parse_hex(&typed) {
                    *self.editing.of_mut(&mut self.custom) = color;
                }
                self.hex = typed;
            }
            Message::StartFrom(theme) => {
                self.custom = theme.palette();
                self.hex = hex(self.editing.of(&self.custom));
            }
            Message::UseCustom => self.in_use = true,
            Message::Zoom(zoom) => return Action::Zoom(zoom),
            Message::Sample => return Action::None,
        }

        if self.in_use {
            Action::Use(self.custom_theme())
        } else {
            Action::None
        }
    }

    pub fn view<'a>(&'a self, shown: &Theme, zoom: f32) -> Element<'a, Message> {
        let gallery = column![
            row(Theme::ALL.iter().map(|theme| preview(theme, theme == shown)))
                .spacing(10)
                .wrap(),
            note(
                "Each card is drawn with a different theme at the same \
                 time, using the `themer` widget. Press Use to switch the \
                 whole app."
            ),
        ]
        .spacing(12);

        let base = shown.palette();
        let extended = shown.extended_palette();
        let colors = column![
            row(Slot::ALL.map(|slot| {
                let color = slot.of(&base);
                swatch(slot.name(), color, readable_on(color), true)
            }))
            .spacing(8),
            note(
                "Above: the six colors a theme is defined by. Below: the \
                 shades iced works out from them, which widgets actually use."
            ),
            shades("Background", [
                ("base", extended.background.base),
                ("weakest", extended.background.weakest),
                ("weaker", extended.background.weaker),
                ("weak", extended.background.weak),
                ("neutral", extended.background.neutral),
                ("strong", extended.background.strong),
                ("stronger", extended.background.stronger),
                ("strongest", extended.background.strongest),
            ]),
            shades("Primary", trio(extended.primary.weak, extended.primary.base, extended.primary.strong)),
            shades("Secondary", trio(extended.secondary.weak, extended.secondary.base, extended.secondary.strong)),
            shades("Success", trio(extended.success.weak, extended.success.base, extended.success.strong)),
            shades("Warning", trio(extended.warning.weak, extended.warning.base, extended.warning.strong)),
            shades("Danger", trio(extended.danger.weak, extended.danger.base, extended.danger.strong)),
        ]
        .spacing(8);

        let editing = self.editing.of(&self.custom);
        let [red, green, blue, _] = editing.into_rgba8();
        let contrast = self.custom.text.relative_contrast(self.custom.background);

        let builder = row![
            column![
                row(Slot::ALL.map(|slot| {
                    let color = slot.of(&self.custom);
                    button(
                        column![
                            container(space().width(Fill).height(22)).style(move |_theme| {
                                container::Style {
                                    background: Some(color.into()),
                                    border: border::rounded(4).width(1).color(readable_on(color).scale_alpha(0.4)),
                                    ..container::Style::default()
                                }
                            }),
                            text(slot.name()).size(13),
                        ]
                        .spacing(4)
                        .align_x(Center),
                    )
                    .width(Fill)
                    .padding(6)
                    .style(if slot == self.editing {
                        button::primary
                    } else {
                        button::secondary
                    })
                    .on_press(Message::Edit(slot))
                    .into()
                }))
                .spacing(6),
                channel("Red", red, 0),
                channel("Green", green, 1),
                channel("Blue", blue, 2),
                row![
                    text("Hex").width(60),
                    text_input("#rrggbb", &self.hex)
                        .on_input(Message::Hex)
                        .font(Font::MONOSPACE)
                        .width(120),
                    text(if parse_hex(&self.hex).is_some() {
                        ""
                    } else {
                        "Needs six hex digits, like #3fb6a8"
                    })
                    .style(text::danger),
                ]
                .spacing(10)
                .align_y(Center),
                row![
                    text("Start from"),
                    button("Light")
                        .style(button::secondary)
                        .on_press(Message::StartFrom(Theme::Light)),
                    button("Dark")
                        .style(button::secondary)
                        .on_press(Message::StartFrom(Theme::Dark)),
                    button("The theme on screen")
                        .style(button::secondary)
                        .on_press(Message::StartFrom(shown.clone())),
                ]
                .spacing(8)
                .align_y(Center),
                text!(
                    "Text on background contrast: {contrast:.1} to 1. {}",
                    if contrast >= 4.5 {
                        "Comfortable to read."
                    } else if contrast >= 3.0 {
                        "Readable only at large sizes."
                    } else {
                        "Too low to read comfortably."
                    }
                )
                .style(if contrast >= 4.5 { text::secondary } else { text::danger }),
            ]
            .spacing(12)
            .width(Fill),
            column![
                themer(
                    Some(self.custom_theme()),
                    container(sample()).padding(16).width(Fill).style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        container::Style {
                            background: Some(palette.background.base.color.into()),
                            text_color: Some(palette.background.base.text),
                            border: border::rounded(8).width(1).color(palette.background.strong.color),
                            ..container::Style::default()
                        }
                    }),
                ),
                button(if self.in_use {
                    "In use: edits apply as you make them"
                } else {
                    "Use this theme for the whole app"
                })
                .width(Fill)
                .on_press_maybe((!self.in_use).then_some(Message::UseCustom)),
            ]
            .spacing(12)
            .width(330),
        ]
        .spacing(24);

        let zooms = column![
            row([0.8_f32, 0.9, 1.0, 1.1, 1.25, 1.5].map(|level| {
                button(text!("{:.0}%", level * 100.0))
                    .style(if (level - zoom).abs() < 0.001 {
                        button::primary
                    } else {
                        button::secondary
                    })
                    .on_press(Message::Zoom(level))
                    .into()
            }))
            .spacing(8),
            note("Scales every widget and all text in the window. This is separate from the display's own scaling, which iced already follows."),
        ]
        .spacing(12);

        page(
            "Themes",
            "iced ships with 22 themes and can build one from six colors. \
             A theme is a value in the app's state, so changing it is \
             instant and needs no restart.",
            column![
                section("Built-in themes", gallery),
                section("Colors of the theme on screen", colors),
                section("Make your own", builder),
                section("Zoom", zooms),
            ]
            .spacing(16),
        )
    }
}

/// A small card drawn entirely in `theme`, whatever the app's theme is.
fn preview<'a>(theme: &Theme, is_shown: bool) -> Element<'a, Message> {
    themer(
        Some(theme.clone()),
        container(
            column![
                text(theme.to_string()).font(BOLD),
                row![
                    checkbox(true).on_toggle(|_| Message::Sample),
                    toggler(true).on_toggle(|_| Message::Sample),
                    progress_bar(0.0..=1.0, 0.6).girth(8).length(60),
                ]
                .spacing(8)
                .align_y(Center),
                row![
                    button(text(if is_shown { "In use" } else { "Use" }).size(13))
                        .padding([3, 10])
                        .on_press_maybe((!is_shown).then(|| Message::Pick(theme.clone()))),
                    text("Sample text").size(13),
                ]
                .spacing(8)
                .align_y(Center),
            ]
            .spacing(8),
        )
        .padding(12)
        .width(214)
        .style(move |theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.base.color.into()),
                text_color: Some(palette.background.base.text),
                border: border::rounded(8)
                    .width(if is_shown { 3 } else { 1 })
                    .color(if is_shown {
                        palette.primary.base.color
                    } else {
                        palette.background.strong.color
                    }),
                ..container::Style::default()
            }
        }),
    )
    .into()
}

/// A handful of widgets, for previewing the custom theme.
fn sample<'a>() -> Element<'a, Message> {
    column![
        text("Preview").size(18).font(BOLD),
        text("Body text in the text color.").size(14),
        row![
            button("Primary").on_press(Message::Sample),
            button("Success").style(button::success).on_press(Message::Sample),
            button("Danger").style(button::danger).on_press(Message::Sample),
        ]
        .spacing(6),
        row![
            checkbox(true).label("Checked").on_toggle(|_| Message::Sample),
            toggler(true).label("On").on_toggle(|_| Message::Sample),
        ]
            .spacing(14)
            .align_y(Center),
        progress_bar(0.0..=1.0, 0.65).girth(8),
        progress_bar(0.0..=1.0, 0.4).girth(8).style(progress_bar::warning),
        text("Warning text").size(14).style(text::warning),
    ]
    .spacing(10)
    .into()
}

fn channel<'a>(name: &'a str, value: u8, index: usize) -> Element<'a, Message> {
    row![
        text(name).width(60),
        slider(0..=255, value, move |value| Message::Channel(index, value)),
        text(value).font(Font::MONOSPACE).width(36),
    ]
    .spacing(10)
    .align_y(Center)
    .into()
}

fn trio(
    weak: palette::Pair,
    base: palette::Pair,
    strong: palette::Pair,
) -> [(&'static str, palette::Pair); 3] {
    [("weak", weak), ("base", base), ("strong", strong)]
}

fn shades<'a, const N: usize>(
    name: &'a str,
    pairs: [(&'static str, palette::Pair); N],
) -> Element<'a, Message> {
    row![
        text(name).width(100),
        row(pairs.map(|(label, pair)| swatch(label, pair.color, pair.text, false))).spacing(6),
    ]
    .spacing(10)
    .align_y(Center)
    .into()
}

fn swatch<'a>(label: &'a str, color: Color, ink: Color, tall: bool) -> Element<'a, Message> {
    container(
        column![
            text(label).size(13),
            text(hex(color)).size(12).font(Font::MONOSPACE),
        ]
        .align_x(Center),
    )
    .center_x(Fill)
    .padding(if tall { 12 } else { 5 })
    .style(move |_theme| container::Style {
        background: Some(color.into()),
        text_color: Some(ink),
        border: border::rounded(6).width(1).color(ink.scale_alpha(0.25)),
        ..container::Style::default()
    })
    .into()
}

/// Black or white, whichever is easier to read on `color`.
fn readable_on(color: Color) -> Color {
    if color.relative_luminance() > 0.4 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn hex(color: Color) -> String {
    let [red, green, blue, _] = color.into_rgba8();
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn parse_hex(typed: &str) -> Option<Color> {
    let digits = typed.trim().strip_prefix('#').unwrap_or(typed.trim());
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(Color::from_rgb8(channel(0)?, channel(2)?, channel(4)?))
}
