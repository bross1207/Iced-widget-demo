//! Things that sit on top of the page or move: dialogs, toasts, tooltips,
//! hover layers, pointer tracking and eased animation.

use std::time::{Duration, Instant};

use iced::animation::{Animation, Easing};
use iced::widget::{
    button, center, column, container, hover, mouse_area, opaque, operation,
    pick_list, pin, responsive, right, row, scrollable, sensor, space, stack, text,
    text_input, tooltip,
};
use iced::{
    Bottom, Center, Color, Element, Fill, Point, Subscription, Task, Theme,
    window,
};

use crate::ui::{BOLD, note, page, section};

const DIALOG_FIELD: &str = "overlays-dialog-name";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Info,
    Success,
    Danger,
}

struct Toast {
    id: u64,
    kind: Kind,
    words: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Linear,
    EaseInOut,
    EaseOutCubic,
    EaseOutBack,
    EaseOutElastic,
    EaseOutBounce,
}

impl Motion {
    const ALL: [Motion; 6] = [
        Motion::Linear,
        Motion::EaseInOut,
        Motion::EaseOutCubic,
        Motion::EaseOutBack,
        Motion::EaseOutElastic,
        Motion::EaseOutBounce,
    ];

    fn easing(self) -> Easing {
        match self {
            Motion::Linear => Easing::Linear,
            Motion::EaseInOut => Easing::EaseInOut,
            Motion::EaseOutCubic => Easing::EaseOutCubic,
            Motion::EaseOutBack => Easing::EaseOutBack,
            Motion::EaseOutElastic => Easing::EaseOutElastic,
            Motion::EaseOutBounce => Easing::EaseOutBounce,
        }
    }
}

impl std::fmt::Display for Motion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Motion::Linear => "Steady",
            Motion::EaseInOut => "Ease in and out",
            Motion::EaseOutCubic => "Slow to a stop",
            Motion::EaseOutBack => "Overshoot and settle",
            Motion::EaseOutElastic => "Springy",
            Motion::EaseOutBounce => "Bounce",
        })
    }
}

fn slide(at_end: bool, motion: Motion) -> Animation<bool> {
    Animation::new(at_end)
        .easing(motion.easing())
        .duration(Duration::from_millis(900))
}

pub struct State {
    dialog_open: bool,
    dialog_name: String,
    saved_name: Option<String>,
    toasts: Vec<Toast>,
    next_toast: u64,
    pointer: Option<Point>,
    presses: u32,
    right_presses: u32,
    double_clicks: u32,
    marker_visible: bool,
    motion: Motion,
    slide: Animation<bool>,
    now: Instant,
}

impl Default for State {
    fn default() -> Self {
        Self {
            dialog_open: false,
            dialog_name: String::new(),
            saved_name: None,
            toasts: Vec::new(),
            next_toast: 0,
            pointer: None,
            presses: 0,
            right_presses: 0,
            double_clicks: 0,
            marker_visible: false,
            motion: Motion::EaseOutBack,
            slide: slide(false, Motion::EaseOutBack),
            now: Instant::now(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenDialog,
    CloseDialog,
    DialogName(String),
    SaveDialog,
    Toast(Kind),
    DismissToast(u64),
    PointerMoved(Point),
    PointerLeft,
    Pressed,
    RightPressed,
    DoubleClicked,
    MarkerShown,
    MarkerHidden,
    Motion(Motion),
    Slide,
    Frame(Instant),
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenDialog => {
                self.dialog_open = true;
                self.dialog_name = self.saved_name.clone().unwrap_or_default();
                // Put the cursor in the dialog's field, ready for typing.
                return operation::focus(DIALOG_FIELD);
            }
            Message::CloseDialog => self.dialog_open = false,
            Message::DialogName(name) => self.dialog_name = name,
            Message::SaveDialog => {
                let name = self.dialog_name.trim();
                if !name.is_empty() {
                    self.saved_name = Some(name.to_owned());
                    self.dialog_open = false;
                    return self.toast(Kind::Success, "Saved the name".to_owned());
                }
            }
            Message::Toast(kind) => {
                let words = match kind {
                    Kind::Info => "Sync finished",
                    Kind::Success => "Report exported",
                    Kind::Danger => "WT-03 stopped responding",
                };
                return self.toast(kind, words.to_owned());
            }
            Message::DismissToast(id) => self.toasts.retain(|toast| toast.id != id),
            Message::PointerMoved(point) => self.pointer = Some(point),
            Message::PointerLeft => self.pointer = None,
            Message::Pressed => self.presses += 1,
            Message::RightPressed => self.right_presses += 1,
            Message::DoubleClicked => self.double_clicks += 1,
            Message::MarkerShown => self.marker_visible = true,
            Message::MarkerHidden => self.marker_visible = false,
            Message::Motion(motion) => {
                self.motion = motion;
                self.slide = slide(self.slide.value(), motion);
            }
            Message::Slide => {
                self.now = Instant::now();
                self.slide.go_mut(!self.slide.value(), self.now);
            }
            Message::Frame(now) => self.now = now,
        }
        Task::none()
    }

    /// Shows a toast and schedules its own removal four seconds later.
    fn toast(&mut self, kind: Kind, words: String) -> Task<Message> {
        let id = self.next_toast;
        self.next_toast += 1;
        self.toasts.push(Toast { id, kind, words });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }

        Task::perform(tokio::time::sleep(Duration::from_secs(4)), move |()| {
            Message::DismissToast(id)
        })
    }

    /// Frames are only requested while something is moving.
    pub fn subscription(&self) -> Subscription<Message> {
        if self.slide.is_animating(self.now) {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let dialogs = column![
            row![
                button("Open a dialog").on_press(Message::OpenDialog),
                text(match &self.saved_name {
                    Some(name) => format!("Saved name: {name}"),
                    None => "Nothing saved yet".to_owned(),
                }),
            ]
            .spacing(14)
            .align_y(Center),
            row![
                button("Info toast")
                    .style(button::secondary)
                    .on_press(Message::Toast(Kind::Info)),
                button("Success toast")
                    .style(button::success)
                    .on_press(Message::Toast(Kind::Success)),
                button("Error toast")
                    .style(button::danger)
                    .on_press(Message::Toast(Kind::Danger)),
            ]
            .spacing(10),
            note(
                "iced has no dialog or toast widget. Both are built here \
                 from a stack: the page, then a layer drawn over it. Toasts \
                 remove themselves after four seconds."
            ),
        ]
        .spacing(12);

        let tip = |label: &'static str, position| {
            tooltip(
                container(text(label)).padding([8, 14]).style(container::bordered_box),
                container(text!("Tooltip: {label}"))
                    .padding(8)
                    .style(container::dark),
                position,
            )
            .gap(6)
        };
        let tips = column![
            row![
                tip("Above", tooltip::Position::Top),
                tip("Below", tooltip::Position::Bottom),
                tip("Left", tooltip::Position::Left),
                tip("Right", tooltip::Position::Right),
                tip("Follows the pointer", tooltip::Position::FollowCursor),
                tooltip(
                    container(text("After a pause")).padding([8, 14]).style(container::bordered_box),
                    container("Shown after 0.6 seconds").padding(8).style(container::dark),
                    tooltip::Position::Top,
                )
                .gap(6)
                .delay(Duration::from_millis(600)),
            ]
            .spacing(10)
            .wrap(),
            note("Hover each box. A tooltip can hold any widget, not only text."),
        ]
        .spacing(12);

        let pointer = row![
            column![
                hover(
                    container(text("Point at this card"))
                        .center_x(Fill)
                        .center_y(110)
                        .style(container::rounded_box),
                    right(
                        row![
                            button(text("Edit").size(13)).padding([2, 8]).on_press(Message::Toast(Kind::Info)),
                            button(text("Delete").size(13))
                                .padding([2, 8])
                                .style(button::danger)
                                .on_press(Message::Toast(Kind::Danger)),
                        ]
                        .spacing(6),
                    )
                    .padding(8),
                ),
                note("Hover: the buttons exist only while the pointer is over the card."),
            ]
            .spacing(8)
            .width(Fill),
            column![
                mouse_area(
                    container(
                        text(match self.pointer {
                            Some(point) => format!("Pointer at {:.0}, {:.0}", point.x, point.y),
                            None => "Move, click, right-click or double-click here".to_owned(),
                        })
                    )
                    .center_x(Fill)
                    .center_y(110)
                    .style(if self.pointer.is_some() {
                        container::primary
                    } else {
                        container::rounded_box
                    }),
                )
                .on_move(Message::PointerMoved)
                .on_exit(Message::PointerLeft)
                .on_press(Message::Pressed)
                .on_right_press(Message::RightPressed)
                .on_double_click(Message::DoubleClicked)
                .interaction(iced::mouse::Interaction::Crosshair),
                text!(
                    "{} presses, {} right presses, {} double clicks",
                    self.presses,
                    self.right_presses,
                    self.double_clicks
                )
                .style(text::secondary),
            ]
            .spacing(8)
            .width(Fill),
        ]
        .spacing(24);

        let watcher = column![
            row![
                container(
                    scrollable(
                        column![
                            text("Scroll down to find the marker."),
                            space().height(260),
                            sensor(
                                container(text("The marker").font(BOLD))
                                    .padding(10)
                                    .style(container::success),
                            )
                            .on_show(|_size| Message::MarkerShown)
                            .on_hide(Message::MarkerHidden),
                            space().height(260),
                            text("The end."),
                        ]
                        .padding(12)
                        .width(Fill),
                    )
                    .height(130),
                )
                .width(Fill)
                .style(container::rounded_box),
                text(if self.marker_visible {
                    "The marker is on screen."
                } else {
                    "The marker is out of view."
                })
                .width(Fill),
            ]
            .spacing(24)
            .align_y(Center),
            note("A sensor tells the page when its content scrolls into or out of view. It is how a long list loads more rows only when needed."),
        ]
        .spacing(12);

        let progress = self.slide.interpolate(0.0_f32, 1.0, self.now);
        let motion = column![
            row![
                button(if self.slide.value() { "Slide back" } else { "Slide across" })
                    .on_press(Message::Slide),
                pick_list(Motion::ALL, Some(self.motion), Message::Motion).width(220),
            ]
            .spacing(14)
            .align_y(Center),
            container(
                responsive(move |size| {
                    // Leave room at both ends for motions that overshoot,
                    // and never let the block leave the track.
                    let margin = size.width * 0.15;
                    let travel = (size.width - 60.0 - 2.0 * margin).max(0.0);
                    let x = (margin + travel * progress).clamp(0.0, (size.width - 60.0).max(0.0));
                    pin(container(space().width(60).height(36)).style(container::primary))
                        .x(x)
                        .y(12)
                        .into()
                })
                .height(60),
            )
            .width(Fill)
            .style(container::rounded_box),
            note(
                "An Animation value holds where the block is heading and \
                 when it set off. Each frame, the view asks it where the \
                 block is now. Frames stop being requested once it arrives."
            ),
        ]
        .spacing(12);

        let content = page(
            "Overlays and motion",
            "Layers over the page, pointer tracking, and movement.",
            column![
                section("Dialog and toasts", dialogs),
                section("Tooltips", tips),
                section("Hover and pointer tracking", pointer),
                section("Noticing what is on screen", watcher),
                section("Animation", motion),
            ]
            .spacing(16),
        );

        let toasts = container(
            column(self.toasts.iter().map(|toast| {
                container(
                    row![
                        text(&toast.words).width(Fill),
                        button(text("Dismiss").size(13))
                            .padding([2, 8])
                            .style(button::secondary)
                            .on_press(Message::DismissToast(toast.id)),
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .padding(12)
                .width(320)
                .style(match toast.kind {
                    Kind::Info => container::dark,
                    Kind::Success => container::success,
                    Kind::Danger => container::danger,
                })
                .into()
            }))
            .spacing(8),
        )
        .padding(20)
        .align_right(Fill)
        .align_y(Bottom)
        .height(Fill);

        let mut layers = stack![content, toasts];

        if self.dialog_open {
            let dialog = container(
                column![
                    text("Name this site").size(20).font(BOLD),
                    text("The page behind is dimmed and cannot be clicked."),
                    text_input("Site name", &self.dialog_name)
                        .id(DIALOG_FIELD)
                        .on_input(Message::DialogName)
                        .on_submit(Message::SaveDialog),
                    row![
                        space::horizontal(),
                        button("Cancel")
                            .style(button::secondary)
                            .on_press(Message::CloseDialog),
                        button("Save").on_press_maybe(
                            (!self.dialog_name.trim().is_empty())
                                .then_some(Message::SaveDialog)
                        ),
                    ]
                    .spacing(10),
                ]
                .spacing(14),
            )
            .padding(22)
            .width(380)
            .style(|theme: &Theme| {
                let mut style = container::bordered_box(theme);
                style.shadow = iced::Shadow {
                    color: Color::BLACK.scale_alpha(0.5),
                    offset: iced::Vector::new(0.0, 8.0),
                    blur_radius: 24.0,
                };
                style
            });

            // `opaque` stops clicks from reaching the page below. Clicking
            // the dimmed area closes the dialog; clicking the dialog itself
            // is swallowed by the inner `opaque`.
            layers = layers.push(opaque(
                mouse_area(center(opaque(dialog)).style(|_theme| {
                    container::Style {
                        background: Some(Color::BLACK.scale_alpha(0.55).into()),
                        ..container::Style::default()
                    }
                }))
                .on_press(Message::CloseDialog),
            ));
        }

        layers.into()
    }
}
