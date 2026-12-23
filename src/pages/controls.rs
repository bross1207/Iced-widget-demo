//! Buttons, toggles, sliders, pickers and progress bars.

use iced::widget::{
    button, checkbox, column, combo_box, pick_list, progress_bar, radio, row,
    slider, toggler, tooltip, vertical_slider, container, text,
};
use iced::{Center, Element, Fill};

use crate::ui::{note, page, section};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Automatic,
    Manual,
    Maintenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Greer,
    Asheville,
    Charleston,
    Savannah,
    Knoxville,
}

impl Site {
    const ALL: [Site; 5] = [
        Site::Greer,
        Site::Asheville,
        Site::Charleston,
        Site::Savannah,
        Site::Knoxville,
    ];
}

impl std::fmt::Display for Site {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Site::Greer => "Greer, SC",
            Site::Asheville => "Asheville, NC",
            Site::Charleston => "Charleston, SC",
            Site::Savannah => "Savannah, GA",
            Site::Knoxville => "Knoxville, TN",
        })
    }
}

const PARTS: [&str; 10] = [
    "Anemometer",
    "Blade bearing",
    "Brake caliper",
    "Gearbox",
    "Generator",
    "Hub",
    "Nacelle fan",
    "Pitch motor",
    "Slip ring",
    "Yaw drive",
];

pub struct State {
    clicks: u32,
    alerts: bool,
    logging: bool,
    locked: bool,
    online: bool,
    mode: Option<Mode>,
    level: f32,
    step: u8,
    height: f32,
    site: Option<Site>,
    parts: combo_box::State<&'static str>,
    part: Option<&'static str>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clicks: 0,
            alerts: true,
            logging: false,
            locked: false,
            online: true,
            mode: Some(Mode::Automatic),
            level: 62.0,
            step: 4,
            height: 40.0,
            site: None,
            parts: combo_box::State::new(PARTS.to_vec()),
            part: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Clicked,
    Alerts(bool),
    Logging(bool),
    Locked(bool),
    Online(bool),
    Mode(Mode),
    Level(f32),
    Step(u8),
    Height(f32),
    Site(Site),
    Part(&'static str),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Clicked => self.clicks += 1,
            Message::Alerts(on) => self.alerts = on,
            Message::Logging(on) => self.logging = on,
            Message::Locked(on) => self.locked = on,
            Message::Online(on) => self.online = on,
            Message::Mode(mode) => self.mode = Some(mode),
            Message::Level(level) => self.level = level,
            Message::Step(step) => self.step = step,
            Message::Height(height) => self.height = height,
            Message::Site(site) => self.site = Some(site),
            Message::Part(part) => self.part = Some(part),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // A button with no `on_press` is drawn disabled; that is the whole
        // mechanism, so "lock the controls" below is one `on_press_maybe`.
        let press = (!self.locked).then_some(Message::Clicked);

        let buttons = column![
            row![
                button("Primary").on_press_maybe(press.clone()),
                button("Secondary")
                    .style(button::secondary)
                    .on_press_maybe(press.clone()),
                button("Success")
                    .style(button::success)
                    .on_press_maybe(press.clone()),
                button("Warning")
                    .style(button::warning)
                    .on_press_maybe(press.clone()),
                button("Danger")
                    .style(button::danger)
                    .on_press_maybe(press.clone()),
                button("Subtle")
                    .style(button::subtle)
                    .on_press_maybe(press.clone()),
                button("Text")
                    .style(button::text)
                    .on_press_maybe(press.clone()),
            ]
            .spacing(10)
            .wrap(),
            row![
                tooltip(
                    button("Hover me").on_press_maybe(press.clone()),
                    container("A tooltip, placed below")
                        .padding(8)
                        .style(container::rounded_box),
                    tooltip::Position::Bottom,
                ),
                button(text("Wide, centered label").width(Fill).center())
                    .width(260)
                    .on_press_maybe(press),
                text!("Pressed {} times", self.clicks),
            ]
            .spacing(10)
            .align_y(Center),
            checkbox(self.locked)
                .label("Lock the buttons (a button with no press handler is disabled)")
                .on_toggle(Message::Locked),
        ]
        .spacing(14);

        let toggles = row![
            column![
                note("Checkbox"),
                checkbox(self.alerts)
                    .label("Send alerts")
                    .on_toggle(Message::Alerts),
                checkbox(self.logging)
                    .label("Keep a log")
                    .style(checkbox::success)
                    .on_toggle(Message::Logging),
                checkbox(true).label("Disabled, checked"),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Radio"),
                radio("Automatic", Mode::Automatic, self.mode, Message::Mode),
                radio("Manual", Mode::Manual, self.mode, Message::Mode),
                radio(
                    "Maintenance",
                    Mode::Maintenance,
                    self.mode,
                    Message::Mode
                ),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Toggler"),
                toggler(self.online)
                    .label(if self.online { "Online" } else { "Offline" })
                    .on_toggle(Message::Online),
                toggler(self.alerts)
                    .label("Same value as \"Send alerts\"")
                    .on_toggle(Message::Alerts),
                toggler(false).label("Disabled"),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(20);

        let sliders = row![
            column![
                note("Slider, any value. Hold Shift for fine steps."),
                slider(0.0..=100.0, self.level, Message::Level)
                    .step(1.0_f32)
                    .shift_step(0.1_f32),
                note("Slider with ten fixed steps"),
                slider(0..=10, self.step, Message::Step),
                note("Progress bars follow the first slider"),
                progress_bar(0.0..=100.0, self.level),
                progress_bar(0.0..=100.0, self.level)
                    .girth(8)
                    .style(progress_bar::success),
                progress_bar(0.0..=100.0, self.level)
                    .girth(8)
                    .style(progress_bar::warning),
                progress_bar(0.0..=100.0, self.level)
                    .girth(8)
                    .style(progress_bar::danger),
                text!(
                    "Level {:.1}   Step {} of 10   Height {:.0}",
                    self.level,
                    self.step,
                    self.height
                ),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Vertical"),
                row![
                    vertical_slider(0.0..=100.0, self.height, Message::Height)
                        .height(190),
                    progress_bar(0.0..=100.0, self.height)
                        .vertical()
                        .length(190)
                        .girth(14),
                ]
                .spacing(16),
            ]
            .spacing(10)
            .align_x(Center),
        ]
        .spacing(30);

        let pickers = row![
            column![
                note("Pick list: choose one from a fixed set"),
                pick_list(Site::ALL, self.site, Message::Site)
                    .placeholder("Choose a site")
                    .width(Fill),
                text(match self.site {
                    Some(site) => format!("Chosen: {site}"),
                    None => "Nothing chosen yet".to_owned(),
                }),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Combo box: type to narrow the list"),
                combo_box(
                    &self.parts,
                    "Type a part name",
                    self.part.as_ref(),
                    Message::Part,
                )
                .width(Fill),
                text(match self.part {
                    Some(part) => format!("Chosen: {part}"),
                    None => "Nothing chosen yet".to_owned(),
                }),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(20);

        page(
            "Controls",
            "The everyday widgets. Every one is styled by the active theme, \
             so try the theme picker at the top while you look at this page.",
            column![
                section("Buttons", buttons),
                section("Checkbox, radio and toggler", toggles),
                section("Sliders and progress bars", sliders),
                section("Pick list and combo box", pickers),
            ]
            .spacing(16),
        )
    }
}
