//! Iced Gallery: a tour of the iced GUI toolkit.
//!
//! The whole program follows iced's one pattern, borrowed from Elm:
//!
//!   state  --view-->  widgets  --user input-->  Message  --update-->  state
//!
//! `view` never changes anything; it describes the screen for the current
//! state. Every change goes through `update` as a `Message`. Each page in
//! `pages/` repeats the same pattern on a small scale, and this file wraps
//! the pages' messages in its own.

mod pages;
mod ui;

use iced::keyboard::{self, Key};
use iced::widget::{
    button, column, container, pick_list, row, rule, scrollable, space, text,
};
use iced::{Center, Element, Fill, Subscription, Task, Theme, system, theme};

use pages::{
    background, controls, data, drawing, entry, layout, media, overlays,
    panes, themes, typography,
};

fn main() -> iced::Result {
    iced::application(Gallery::new, Gallery::update, Gallery::view)
        .title(Gallery::title)
        .theme(Gallery::theme)
        .subscription(Gallery::subscription)
        .scale_factor(|gallery| gallery.zoom)
        .window_size((1220.0, 860.0))
        .antialiasing(true)
        .centered()
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Controls,
    Entry,
    Typography,
    Layout,
    Data,
    Panes,
    Drawing,
    Media,
    Overlays,
    Background,
    Themes,
}

impl Page {
    const ALL: [Page; 11] = [
        Page::Controls,
        Page::Entry,
        Page::Typography,
        Page::Layout,
        Page::Data,
        Page::Panes,
        Page::Drawing,
        Page::Media,
        Page::Overlays,
        Page::Background,
        Page::Themes,
    ];

    fn name(self) -> &'static str {
        match self {
            Page::Controls => "Controls",
            Page::Entry => "Text entry",
            Page::Typography => "Text",
            Page::Layout => "Layout",
            Page::Data => "Data",
            Page::Panes => "Panes",
            Page::Drawing => "Drawing",
            Page::Media => "Media",
            Page::Overlays => "Overlays and motion",
            Page::Background => "Background work",
            Page::Themes => "Themes",
        }
    }

    /// The one-word name used on the command line: `--page drawing`.
    fn key(self) -> &'static str {
        match self {
            Page::Controls => "controls",
            Page::Entry => "entry",
            Page::Typography => "text",
            Page::Layout => "layout",
            Page::Data => "data",
            Page::Panes => "panes",
            Page::Drawing => "drawing",
            Page::Media => "media",
            Page::Overlays => "overlays",
            Page::Background => "background",
            Page::Themes => "themes",
        }
    }

    fn from_key(key: &str) -> Option<Page> {
        let wanted = key.trim().to_lowercase();
        Page::ALL.into_iter().find(|page| page.key() == wanted)
    }
}

/// What the theme picker offers: follow the operating system, or one
/// particular theme.
#[derive(Debug, Clone, PartialEq)]
enum Choice {
    System,
    Named(Theme),
}

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Choice::System => f.write_str("Follow system"),
            Choice::Named(theme) => write!(f, "{theme}"),
        }
    }
}

struct Gallery {
    page: Page,
    choice: Choice,
    choices: Vec<Choice>,
    /// Whether the operating system is in light or dark mode, as iced last
    /// reported it. Only needed to show what "Follow system" resolved to.
    system: theme::Mode,
    zoom: f32,
    controls: controls::State,
    entry: entry::State,
    typography: typography::State,
    layout: layout::State,
    data: data::State,
    panes: panes::State,
    drawing: drawing::State,
    media: media::State,
    overlays: overlays::State,
    background: background::State,
    themes: themes::State,
}

#[derive(Debug, Clone)]
enum Message {
    Go(Page),
    Chose(Choice),
    StepTheme(isize),
    SystemMode(theme::Mode),
    Controls(controls::Message),
    Entry(entry::Message),
    Typography(typography::Message),
    Layout(layout::Message),
    Data(data::Message),
    Panes(panes::Message),
    Drawing(drawing::Message),
    Media(media::Message),
    Overlays(overlays::Message),
    Background(background::Message),
    Themes(themes::Message),
}

impl Gallery {
    fn new() -> (Self, Task<Message>) {
        let choices: Vec<Choice> = std::iter::once(Choice::System)
            .chain(Theme::ALL.iter().cloned().map(Choice::Named))
            .collect();

        let wanted = |flag: &str, variable: &str| {
            let mut arguments = std::env::args().skip(1);
            let mut found = None;
            while let Some(argument) = arguments.next() {
                if argument == flag {
                    found = arguments.next();
                }
            }
            found.or_else(|| std::env::var(variable).ok())
        };

        let page = wanted("--page", "ICED_GALLERY_PAGE")
            .and_then(|name| Page::from_key(&name))
            .unwrap_or(Page::Controls);
        let choice = wanted("--theme", "ICED_GALLERY_THEME")
            .and_then(|name| {
                choices
                    .iter()
                    .find(|choice| choice.to_string().eq_ignore_ascii_case(name.trim()))
                    .cloned()
            })
            .unwrap_or(Choice::System);

        (
            Self {
                page,
                choice,
                choices,
                system: theme::Mode::None,
                zoom: 1.0,
                controls: controls::State::default(),
                entry: entry::State::default(),
                typography: typography::State::default(),
                layout: layout::State::default(),
                data: data::State::default(),
                panes: panes::State::default(),
                drawing: drawing::State::default(),
                media: media::State::default(),
                overlays: overlays::State::default(),
                background: background::State::default(),
                themes: themes::State::default(),
            },
            // Ask once at startup; the subscription below reports changes.
            system::theme().map(Message::SystemMode),
        )
    }

    fn title(&self) -> String {
        format!("Iced Gallery - {}", self.page.name())
    }

    /// Returning `None` tells iced to match the operating system.
    fn theme(&self) -> Option<Theme> {
        match &self.choice {
            Choice::System => None,
            Choice::Named(theme) => Some(theme.clone()),
        }
    }

    /// The theme actually on screen, including when following the system.
    fn shown_theme(&self) -> Theme {
        self.theme()
            .unwrap_or_else(|| <Theme as theme::Base>::default(self.system))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => {
                if self.page == Page::Drawing {
                    self.drawing.pause();
                }
                self.page = page;
            }
            Message::Chose(choice) => {
                self.choice = choice;
                self.themes.released();
            }
            Message::StepTheme(by) => {
                let count = self.choices.len() as isize;
                let next = match self
                    .choices
                    .iter()
                    .position(|choice| *choice == self.choice)
                {
                    Some(at) => (at as isize + by).rem_euclid(count),
                    // From a custom theme, step into the list at its start.
                    None => 0,
                };
                self.choice = self.choices[next as usize].clone();
                self.themes.released();
            }
            Message::SystemMode(mode) => self.system = mode,

            // A page's `update` may hand back a task of its own messages;
            // `map` wraps those the same way its `view` is wrapped.
            Message::Controls(message) => self.controls.update(message),
            Message::Entry(message) => {
                return self.entry.update(message).map(Message::Entry);
            }
            Message::Typography(message) => self.typography.update(message),
            Message::Layout(message) => {
                return self.layout.update(message).map(Message::Layout);
            }
            Message::Data(message) => self.data.update(message),
            Message::Panes(message) => self.panes.update(message),
            Message::Drawing(message) => self.drawing.update(message),
            Message::Media(message) => self.media.update(message),
            Message::Overlays(message) => {
                return self.overlays.update(message).map(Message::Overlays);
            }
            Message::Background(message) => {
                return self.background.update(message).map(Message::Background);
            }
            Message::Themes(message) => match self.themes.update(message) {
                themes::Action::None => {}
                themes::Action::Use(theme) => self.choice = Choice::Named(theme),
                themes::Action::Zoom(zoom) => self.zoom = zoom,
            },
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        let shortcuts = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. } if modifiers.command() => {
                match key.as_ref() {
                    Key::Character("]") => Some(Message::StepTheme(1)),
                    Key::Character("[") => Some(Message::StepTheme(-1)),
                    _ => None,
                }
            }
            _ => None,
        });

        // Only the page on screen gets its timers and event streams.
        let page = match self.page {
            Page::Drawing => self.drawing.subscription().map(Message::Drawing),
            Page::Overlays => self.overlays.subscription().map(Message::Overlays),
            Page::Background => self.background.subscription().map(Message::Background),
            _ => Subscription::none(),
        };

        Subscription::batch([
            system::theme_changes().map(Message::SystemMode),
            shortcuts,
            page,
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let shown = self.shown_theme();

        let header = container(
            row![
                text("Iced Gallery").size(20).font(ui::BOLD),
                text(format!("iced {}", env!("ICED_VERSION"))).style(text::secondary),
                space::horizontal(),
                text(match self.choice {
                    Choice::System => format!("Theme (system: {shown})"),
                    Choice::Named(_) => "Theme".to_owned(),
                }),
                button("<")
                    .style(button::secondary)
                    .on_press(Message::StepTheme(-1)),
                pick_list(self.choices.as_slice(), Some(&self.choice), Message::Chose)
                    .width(220),
                button(">")
                    .style(button::secondary)
                    .on_press(Message::StepTheme(1)),
            ]
            .spacing(10)
            .align_y(Center),
        )
        .padding([10, 16]);

        let sidebar = container(
            column![
                scrollable(
                    column(Page::ALL.into_iter().map(|page| {
                        button(text(page.name()).width(Fill))
                            .width(Fill)
                            .padding([8, 12])
                            .style(if page == self.page {
                                button::primary
                            } else {
                                button::text
                            })
                            .on_press(Message::Go(page))
                            .into()
                    }))
                    .spacing(4),
                )
                .height(Fill),
                text(if cfg!(target_os = "macos") {
                    "Cmd+[ and Cmd+] step through the themes"
                } else {
                    "Ctrl+[ and Ctrl+] step through the themes"
                })
                .size(12)
                .style(text::secondary),
            ]
            .spacing(10)
            .padding(10),
        )
        .width(200)
        .height(Fill)
        .style(container::bordered_box);

        let content: Element<'_, Message> = match self.page {
            Page::Controls => self.controls.view().map(Message::Controls),
            Page::Entry => self.entry.view(&shown).map(Message::Entry),
            Page::Typography => self.typography.view(&shown).map(Message::Typography),
            Page::Layout => self.layout.view().map(Message::Layout),
            Page::Data => self.data.view().map(Message::Data),
            Page::Panes => self.panes.view().map(Message::Panes),
            Page::Drawing => self.drawing.view().map(Message::Drawing),
            Page::Media => self.media.view().map(Message::Media),
            Page::Overlays => self.overlays.view().map(Message::Overlays),
            Page::Background => self.background.view().map(Message::Background),
            Page::Themes => self.themes.view(&shown, self.zoom).map(Message::Themes),
        };

        column![header, rule::horizontal(1), row![sidebar, content].height(Fill)].into()
    }
}
