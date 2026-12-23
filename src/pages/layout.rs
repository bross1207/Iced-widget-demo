//! Rows, columns, grids, layers and scrolling.

use iced::widget::{
    button, column, container, float, grid, operation, pick_list, pin,
    responsive, row, rule, scrollable, slider, space, stack, text,
};
use iced::{
    Center, Color, Element, Fill, FillPortion, Shadow, Task, Theme, Vector,
    border, gradient,
};

use crate::ui::{note, page, section};

const TALL_LIST: &str = "layout-tall-list";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

impl Align {
    const ALL: [Align; 3] = [Align::Start, Align::Center, Align::End];
}

impl std::fmt::Display for Align {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Align::Start => "Top",
            Align::Center => "Middle",
            Align::End => "Bottom",
        })
    }
}

impl From<Align> for iced::alignment::Vertical {
    fn from(align: Align) -> Self {
        match align {
            Align::Start => Self::Top,
            Align::Center => Self::Center,
            Align::End => Self::Bottom,
        }
    }
}

pub struct State {
    spacing: f32,
    padding: f32,
    align: Align,
    columns: u8,
    badge_x: f32,
    badge_y: f32,
    lift: f32,
    narrow: f32,
    scrolled: (f32, f32),
}

impl Default for State {
    fn default() -> Self {
        Self {
            spacing: 10.0,
            padding: 10.0,
            align: Align::Center,
            columns: 6,
            badge_x: 150.0,
            badge_y: 40.0,
            lift: 1.0,
            narrow: 700.0,
            scrolled: (0.0, 0.0),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Spacing(f32),
    Padding(f32),
    Align(Align),
    Columns(u8),
    BadgeX(f32),
    BadgeY(f32),
    Lift(f32),
    Narrow(f32),
    Scrolled(scrollable::Viewport),
    JumpToEnd,
    JumpToStart,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Spacing(spacing) => self.spacing = spacing,
            Message::Padding(padding) => self.padding = padding,
            Message::Align(align) => self.align = align,
            Message::Columns(columns) => self.columns = columns,
            Message::BadgeX(x) => self.badge_x = x,
            Message::BadgeY(y) => self.badge_y = y,
            Message::Lift(lift) => self.lift = lift,
            Message::Narrow(narrow) => self.narrow = narrow,
            Message::Scrolled(viewport) => {
                let offset = viewport.relative_offset();
                self.scrolled = (offset.x, offset.y);
            }
            Message::JumpToEnd => {
                return operation::snap_to_end(TALL_LIST);
            }
            Message::JumpToStart => {
                return operation::snap_to(
                    TALL_LIST,
                    scrollable::RelativeOffset::START,
                );
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let rows = column![
            row![
                labelled("Spacing", slider(0.0..=40.0, self.spacing, Message::Spacing)),
                labelled("Padding", slider(0.0..=40.0, self.padding, Message::Padding)),
                labelled(
                    "Vertical alignment",
                    pick_list(Align::ALL, Some(self.align), Message::Align)
                ),
            ]
            .spacing(20),
            container(
                row![
                    block("Shrink", 40.0),
                    block("Fixed 120", 70.0).width(120),
                    block("Fill, 1 part", 40.0).width(FillPortion(1)),
                    block("Fill, 2 parts", 100.0).width(FillPortion(2)),
                ]
                .spacing(self.spacing)
                .padding(self.padding)
                .align_y(self.align),
            )
            .style(container::rounded_box),
            note(
                "A row of four boxes. The widths are: as small as the label, \
                 a fixed 120 pixels, and one and two shares of what is left."
            ),
        ]
        .spacing(12);

        let wrapping = column![
            row((1..=14).map(|n| {
                container(text!("Item {n}"))
                    .padding([6, 14])
                    .style(container::secondary)
                    .into()
            }))
            .spacing(8)
            .wrap(),
            note("A wrapping row: narrow the window and the items flow onto new lines."),
        ]
        .spacing(12);

        let grid_rows = 12_usize.div_ceil(self.columns as usize);
        let cells = column![
            labelled(
                "Columns",
                slider(1..=12, self.columns, Message::Columns)
            ),
            grid((1..=12).map(|n| {
                container(text!("{n}"))
                    .center(Fill)
                    .style(container::primary)
                    .into()
            }))
            .columns(self.columns as usize)
            .spacing(8)
            // Each row of cells is 56 pixels tall however many there are.
            .height(grid_rows as f32 * 56.0 + (grid_rows - 1) as f32 * 8.0),
            note("Twelve cells. The grid works out the rows from the number of columns."),
        ]
        .spacing(12);

        let layers = row![
            column![
                note("Stack and pin: a badge placed at exact coordinates over a panel"),
                stack![
                    container(text("Base layer").style(text::secondary))
                        .center_x(Fill)
                        .height(150)
                        .padding(10)
                        .style(container::rounded_box),
                    pin(container("Pinned")
                        .padding([4, 10])
                        .style(container::danger))
                    .x(self.badge_x)
                    .y(self.badge_y),
                ],
                labelled("Across", slider(0.0..=300.0, self.badge_x, Message::BadgeX)),
                labelled("Down", slider(0.0..=115.0, self.badge_y, Message::BadgeY)),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Float: a widget drawn enlarged, over its neighbours, without moving them"),
                row![
                    plain_card("Left"),
                    float(plain_card("Floating"))
                        .scale(self.lift)
                        .translate(|_, _| Vector::ZERO)
                        .style(|_theme| float::Style {
                            shadow: Shadow {
                                color: Color::BLACK.scale_alpha(0.4),
                                offset: Vector::new(0.0, 6.0),
                                blur_radius: 18.0,
                            },
                            shadow_border_radius: border::radius(8),
                        }),
                    plain_card("Right"),
                ]
                .spacing(10)
                .height(150)
                .align_y(Center),
                labelled("Size", slider(1.0..=1.8, self.lift, Message::Lift).step(0.01_f32)),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(24);

        let adaptive = column![
            labelled(
                "Width given to the panel",
                slider(260.0..=900.0, self.narrow, Message::Narrow)
            ),
            container(
                responsive(|size| {
                    let cards = ["Wind", "Power", "Temperature"].map(|name| {
                        container(text(name))
                            .padding(12)
                            .width(Fill)
                            .style(container::secondary)
                            .into()
                    });
                    let wide = size.width >= 520.0;

                    column![
                        text!(
                            "This panel was given {:.0} pixels, so it lays \
                             its cards out {}.",
                            size.width,
                            if wide { "side by side" } else { "in a pile" }
                        ),
                        if wide {
                            Element::from(row(cards).spacing(8))
                        } else {
                            Element::from(column(cards).spacing(8))
                        },
                    ]
                    .spacing(10)
                    .into()
                })
                .height(225),
            )
            .width(self.narrow)
            .padding(10)
            .style(container::rounded_box),
        ]
        .spacing(12);

        let scrolling = row![
            column![
                note("Vertical, with a message for every scroll"),
                scrollable(
                    column((1..=40).map(|n| {
                        text!("Reading {n:02}:  {:.1} m/s", 4.0 + (n as f32 * 0.7).sin() * 3.0)
                            .into()
                    }))
                    .spacing(4)
                    .padding(10)
                    .width(Fill),
                )
                .id(TALL_LIST)
                .height(170)
                .on_scroll(Message::Scrolled)
                .style(|theme, status| {
                    let mut style = scrollable::default(theme, status);
                    style.container = container::rounded_box(theme);
                    style
                }),
                row![
                    button("Top")
                        .style(button::secondary)
                        .on_press(Message::JumpToStart),
                    button("Bottom")
                        .style(button::secondary)
                        .on_press(Message::JumpToEnd),
                    text!("{:.0}% of the way down", self.scrolled.1 * 100.0),
                ]
                .spacing(10)
                .align_y(Center),
            ]
            .spacing(10)
            .width(Fill),
            column![
                note("Both directions at once"),
                scrollable(
                    grid((0..80).map(|n| {
                        container(text!("{n:02}"))
                            .center(Fill)
                            .style(container::secondary)
                            .into()
                    }))
                    .columns(10)
                    .spacing(6)
                    .width(900)
                    .height(grid::aspect_ratio(1, 1)),
                )
                .direction(scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::new(),
                    horizontal: scrollable::Scrollbar::new(),
                })
                .height(214),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(24);

        let boxes = column![
            row![
                styled("rounded_box", container::rounded_box),
                styled("bordered_box", container::bordered_box),
                styled("dark", container::dark),
                styled("primary", container::primary),
            ]
            .spacing(10),
            row![
                styled("secondary", container::secondary),
                styled("success", container::success),
                styled("warning", container::warning),
                styled("danger", container::danger),
            ]
            .spacing(10),
            container(
                row![
                    text("A style written by hand: gradient, rounded corners, border and shadow")
                        .color(Color::WHITE),
                    space::horizontal(),
                    rule::vertical(1),
                    text("rule and space").color(Color::WHITE),
                ]
                .spacing(14)
                .height(24)
                .align_y(Center),
            )
            .padding(16)
            .width(Fill)
            .style(|theme: &Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(
                        gradient::Linear::new(std::f32::consts::FRAC_PI_2)
                            .add_stop(0.0, palette.primary.strong.color)
                            .add_stop(1.0, palette.danger.base.color)
                            .into(),
                    ),
                    border: border::rounded(14)
                        .width(2)
                        .color(palette.background.strongest.color),
                    shadow: Shadow {
                        color: Color::BLACK.scale_alpha(0.35),
                        offset: Vector::new(0.0, 5.0),
                        blur_radius: 14.0,
                    },
                    ..container::Style::default()
                }
            }),
        ]
        .spacing(10);

        page(
            "Layout",
            "How widgets are arranged. Sizes are either fixed, as small as \
             the content, or a share of the space left over.",
            column![
                section("Rows, spacing, padding and sizes", rows),
                section("Wrapping", wrapping),
                section("Grid", cells),
                section("Layers", layers),
                section("Layouts that adapt to their width", adaptive),
                section("Scrolling", scrolling),
                section("Container styles", boxes),
            ]
            .spacing(16),
        )
    }
}

fn labelled<'a>(
    label: &'a str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![text(label), control.into()]
        .spacing(10)
        .align_y(Center)
        .width(Fill)
        .into()
}

fn block<'a>(label: &'a str, height: f32) -> container::Container<'a, Message> {
    container(text(label))
        .padding(8)
        .height(height)
        .style(container::primary)
}

fn plain_card<'a>(label: &'a str) -> Element<'a, Message> {
    container(text(label))
        .center_x(Fill)
        .center_y(90)
        .style(container::bordered_box)
        .into()
}

fn styled<'a>(
    name: &'a str,
    style: fn(&Theme) -> container::Style,
) -> Element<'a, Message> {
    container(text(name))
        .padding(14)
        .center_x(Fill)
        .style(style)
        .into()
}
