//! Resizable, rearrangeable panes, like an editor's split views.

use iced::widget::{button, column, container, pane_grid, row, text};
use iced::{Center, Element, Fill};

use crate::ui::{BOLD, note};

pub struct Pane {
    number: usize,
    pinned: bool,
}

pub struct State {
    panes: pane_grid::State<Pane>,
    focus: Option<pane_grid::Pane>,
    made: usize,
}

impl Default for State {
    fn default() -> Self {
        let (mut panes, first) = pane_grid::State::new(Pane {
            number: 1,
            pinned: false,
        });
        let second = panes
            .split(
                pane_grid::Axis::Vertical,
                first,
                Pane {
                    number: 2,
                    pinned: false,
                },
            )
            .map(|(pane, _)| pane);
        if let Some(second) = second {
            panes.split(
                pane_grid::Axis::Horizontal,
                second,
                Pane {
                    number: 3,
                    pinned: false,
                },
            );
        }

        Self {
            panes,
            focus: Some(first),
            made: 3,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Split(pane_grid::Axis, pane_grid::Pane),
    Close(pane_grid::Pane),
    Clicked(pane_grid::Pane),
    Dragged(pane_grid::DragEvent),
    Resized(pane_grid::ResizeEvent),
    Maximize(pane_grid::Pane),
    Restore,
    Pin(pane_grid::Pane),
    Reset,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Split(axis, pane) => {
                self.made += 1;
                let new = Pane {
                    number: self.made,
                    pinned: false,
                };
                if let Some((pane, _)) = self.panes.split(axis, pane, new) {
                    self.focus = Some(pane);
                }
            }
            Message::Close(pane) => {
                if let Some((_, sibling)) = self.panes.close(pane) {
                    self.focus = Some(sibling);
                }
            }
            Message::Clicked(pane) => self.focus = Some(pane),
            Message::Dragged(pane_grid::DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target);
            }
            Message::Dragged(_) => {}
            Message::Resized(pane_grid::ResizeEvent { split, ratio }) => {
                self.panes.resize(split, ratio);
            }
            Message::Maximize(pane) => self.panes.maximize(pane),
            Message::Restore => self.panes.restore(),
            Message::Pin(pane) => {
                if let Some(pane) = self.panes.get_mut(pane) {
                    pane.pinned = !pane.pinned;
                }
            }
            Message::Reset => *self = Self::default(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let count = self.panes.len();
        let focus = self.focus;

        let grid = pane_grid(&self.panes, |id, pane, is_maximized| {
            let is_focused = focus == Some(id);

            let title = row![
                text!("Pane {}", pane.number).font(BOLD),
                if pane.pinned {
                    text("pinned").size(13).style(text::secondary)
                } else {
                    text("")
                },
            ]
            .spacing(8)
            .align_y(Center);

            let controls = row![
                if is_maximized {
                    small("Restore").on_press(Message::Restore)
                } else {
                    small("Maximize")
                        .on_press_maybe((count > 1).then_some(Message::Maximize(id)))
                },
                small("Close")
                    .style(button::danger)
                    .on_press_maybe(
                        (count > 1 && !pane.pinned).then_some(Message::Close(id))
                    ),
            ]
            .spacing(6);

            let body = container(
                column![
                    button("Split left and right")
                        .on_press(Message::Split(pane_grid::Axis::Vertical, id)),
                    button("Split top and bottom")
                        .on_press(Message::Split(pane_grid::Axis::Horizontal, id)),
                    button(if pane.pinned { "Unpin" } else { "Pin (cannot be closed)" })
                        .style(button::secondary)
                        .on_press(Message::Pin(id)),
                ]
                .spacing(8)
                .align_x(Center),
            )
            .center(Fill);

            pane_grid::Content::new(body)
                .title_bar(
                    pane_grid::TitleBar::new(title)
                        .controls(pane_grid::Controls::new(controls))
                        .always_show_controls()
                        .padding(8)
                        .style(if is_focused {
                            container::primary
                        } else {
                            container::secondary
                        }),
                )
                .style(container::bordered_box)
        })
        .spacing(8)
        .on_click(Message::Clicked)
        .on_drag(Message::Dragged)
        .on_resize(10, Message::Resized);

        column![
            row![
                column![
                    text("Panes").size(26).font(BOLD),
                    text(
                        "Drag the gap between panes to resize. Drag a title \
                         bar onto another pane, or onto an edge, to move it."
                    )
                    .style(text::secondary),
                ]
                .spacing(6)
                .width(Fill),
                text!("{count} panes"),
                button("Reset")
                    .style(button::secondary)
                    .on_press(Message::Reset),
            ]
            .spacing(14)
            .align_y(Center),
            container(grid).width(Fill).height(Fill),
            note("The layout of the panes is ordinary state: this page stores it and could save it to a file."),
        ]
        .spacing(12)
        .padding(24)
        .into()
    }
}

fn small(label: &str) -> button::Button<'_, Message> {
    button(text(label).size(13))
        .padding([2, 8])
        .style(button::secondary)
}
