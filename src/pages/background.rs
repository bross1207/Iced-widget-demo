//! Work that takes time, and events that arrive on their own.
//!
//! `update` must return quickly, because the window cannot redraw while it
//! runs. Slow work is handed back to iced as a `Task`, which runs elsewhere
//! and delivers its result as another message. A `Subscription` is the
//! standing version: a stream of messages for as long as the page asks for it.

use std::time::{Duration, Instant};

use iced::keyboard;
use iced::task::{self, Task, sipper};
use iced::widget::{button, column, progress_bar, row, text, text_input};
use iced::{Center, Element, Fill, Font, Size, Subscription, clipboard, time, window};

use crate::ui::{note, page, section};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Idle,
    Running,
    Finished,
    Cancelled,
}

pub struct State {
    clicks: u32,
    quick: Job,
    download: Job,
    percent: f32,
    cancel: Option<task::Handle>,
    trio: [Option<u64>; 3],
    trio_started: Option<Instant>,
    watch_running: bool,
    watch_elapsed: Duration,
    watch_resumed: Option<Instant>,
    laps: Vec<Duration>,
    last_key: Option<String>,
    window: Option<Size>,
    to_copy: String,
    pasted: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            clicks: 0,
            quick: Job::Idle,
            download: Job::Idle,
            percent: 0.0,
            cancel: None,
            trio: [None; 3],
            trio_started: None,
            watch_running: false,
            watch_elapsed: Duration::ZERO,
            watch_resumed: None,
            laps: Vec::new(),
            last_key: None,
            window: None,
            to_copy: "Copied from Iced Gallery".to_owned(),
            pasted: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Clicked,
    RunQuick,
    QuickDone,
    StartDownload,
    Progress(f32),
    DownloadDone,
    CancelDownload,
    RunTrio,
    TrioDone(usize),
    WatchToggle,
    WatchTick(Instant),
    WatchLap,
    WatchReset,
    Key(String),
    Resized(Size),
    ToggleMaximize,
    ToCopy(String),
    Copy,
    Paste,
    Pasted(Option<String>),
}

async fn pause(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Clicked => self.clicks += 1,

            // One future, one message when it finishes.
            Message::RunQuick => {
                self.quick = Job::Running;
                return Task::perform(pause(2000), |()| Message::QuickDone);
            }
            Message::QuickDone => self.quick = Job::Finished,

            // A job that reports progress as it goes, and can be stopped.
            Message::StartDownload => {
                self.download = Job::Running;
                self.percent = 0.0;

                let job = sipper(|mut progress| async move {
                    for step in 1..=100 {
                        pause(40).await;
                        progress.send(step as f32).await;
                    }
                });
                let (task, handle) =
                    Task::sip(job, Message::Progress, |()| Message::DownloadDone)
                        .abortable();

                // Dropping the handle would not stop the job; calling
                // `abort` on it does.
                self.cancel = Some(handle);
                return task;
            }
            Message::Progress(percent) => self.percent = percent,
            Message::DownloadDone => {
                self.download = Job::Finished;
                self.cancel = None;
            }
            Message::CancelDownload => {
                if let Some(handle) = self.cancel.take() {
                    handle.abort();
                    self.download = Job::Cancelled;
                }
            }

            // Several tasks started together run side by side.
            Message::RunTrio => {
                self.trio = [None; 3];
                self.trio_started = Some(Instant::now());
                return Task::batch([1400, 600, 1000].into_iter().enumerate().map(
                    |(slot, milliseconds)| {
                        Task::perform(pause(milliseconds), move |()| {
                            Message::TrioDone(slot)
                        })
                    },
                ));
            }
            Message::TrioDone(slot) => {
                if let Some(started) = self.trio_started {
                    self.trio[slot] = Some(started.elapsed().as_millis() as u64);
                }
            }

            Message::WatchToggle => {
                if self.watch_running {
                    if let Some(resumed) = self.watch_resumed.take() {
                        self.watch_elapsed += resumed.elapsed();
                    }
                } else {
                    self.watch_resumed = Some(Instant::now());
                }
                self.watch_running = !self.watch_running;
            }
            Message::WatchTick(now) => {
                if let Some(resumed) = self.watch_resumed.replace(now) {
                    self.watch_elapsed += now - resumed;
                }
            }
            Message::WatchLap => {
                self.laps.push(self.watch_elapsed);
                if self.laps.len() > 5 {
                    self.laps.remove(0);
                }
            }
            Message::WatchReset => {
                self.watch_running = false;
                self.watch_elapsed = Duration::ZERO;
                self.watch_resumed = None;
                self.laps.clear();
            }

            Message::Key(key) => self.last_key = Some(key),
            Message::Resized(size) => self.window = Some(size),
            Message::ToggleMaximize => {
                return window::latest().and_then(window::toggle_maximize);
            }

            Message::ToCopy(words) => self.to_copy = words,
            Message::Copy => return clipboard::write(self.to_copy.clone()),
            Message::Paste => return clipboard::read().map(Message::Pasted),
            Message::Pasted(words) => {
                self.pasted = Some(words.unwrap_or_else(|| "(no text on the clipboard)".to_owned()));
            }
        }
        Task::none()
    }

    /// Asked for only while this page is on screen.
    pub fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Some(Message::Key(describe(&key, modifiers)))
            }
            _ => None,
        });
        let resizes = window::resize_events().map(|(_id, size)| Message::Resized(size));

        // The timer exists only while the stopwatch runs. When this stops
        // returning it, iced shuts the timer down.
        let ticks = if self.watch_running {
            time::every(Duration::from_millis(50)).map(Message::WatchTick)
        } else {
            Subscription::none()
        };

        Subscription::batch([keys, resizes, ticks])
    }

    pub fn view(&self) -> Element<'_, Message> {
        let quick = column![
            row![
                button("Run a 2 second job").on_press_maybe(
                    (self.quick != Job::Running).then_some(Message::RunQuick)
                ),
                text(match self.quick {
                    Job::Idle => "Not started",
                    Job::Running => "Working...",
                    _ => "Finished",
                }),
            ]
            .spacing(14)
            .align_y(Center),
            row![
                button("Click while it works")
                    .style(button::secondary)
                    .on_press(Message::Clicked),
                text!("{} clicks", self.clicks),
            ]
            .spacing(14)
            .align_y(Center),
            note("The job waits on a timer in the background, so the window keeps responding."),
        ]
        .spacing(10);

        let download = column![
            row![
                button("Start").on_press_maybe(
                    (self.download != Job::Running).then_some(Message::StartDownload)
                ),
                button("Cancel").style(button::danger).on_press_maybe(
                    (self.download == Job::Running).then_some(Message::CancelDownload)
                ),
                text(match self.download {
                    Job::Idle => "Not started".to_owned(),
                    Job::Running => format!("{:.0}%", self.percent),
                    Job::Finished => "Finished".to_owned(),
                    Job::Cancelled => format!("Cancelled at {:.0}%", self.percent),
                }),
            ]
            .spacing(14)
            .align_y(Center),
            progress_bar(0.0..=100.0, self.percent).style(match self.download {
                Job::Finished => progress_bar::success,
                Job::Cancelled => progress_bar::danger,
                _ => progress_bar::primary,
            }),
            note("A pretend download: it only counts to 100. Each step arrives as its own message."),
        ]
        .spacing(10);

        let trio = column![
            row![
                button("Start three jobs").on_press(Message::RunTrio),
                row(["A, 1.4 s", "B, 0.6 s", "C, 1.0 s"].into_iter().zip(self.trio).map(
                    |(name, finished)| {
                        text(match finished {
                            Some(milliseconds) => format!("{name}: done after {milliseconds} ms"),
                            None if self.trio_started.is_some() => format!("{name}: working"),
                            None => format!("{name}: not started"),
                        })
                        .width(Fill)
                        .into()
                    }
                ))
                .spacing(10)
                .width(Fill),
            ]
            .spacing(14)
            .align_y(Center),
            note("Started together, they finish in order of length, not in the order they were started."),
        ]
        .spacing(10);

        let watch = column![
            row![
                text(clock(self.watch_elapsed)).size(34).font(Font::MONOSPACE),
                button(if self.watch_running { "Stop" } else { "Start" })
                    .on_press(Message::WatchToggle),
                button("Lap")
                    .style(button::secondary)
                    .on_press_maybe(self.watch_running.then_some(Message::WatchLap)),
                button("Reset")
                    .style(button::secondary)
                    .on_press(Message::WatchReset),
            ]
            .spacing(14)
            .align_y(Center),
            text(if self.laps.is_empty() {
                "No laps".to_owned()
            } else {
                self.laps.iter().map(|lap| clock(*lap)).collect::<Vec<_>>().join("   ")
            })
            .font(Font::MONOSPACE)
            .style(text::secondary),
        ]
        .spacing(10);

        let events = row![
            column![
                note("Keyboard"),
                text(match &self.last_key {
                    Some(key) => format!("Last key pressed: {key}"),
                    None => "Press any key".to_owned(),
                }),
            ]
            .spacing(8)
            .width(Fill),
            column![
                note("Window"),
                row![
                    text(match self.window {
                        Some(size) => format!("{:.0} by {:.0}", size.width, size.height),
                        None => "Resize the window to see its size".to_owned(),
                    }),
                    button("Maximize or restore")
                        .style(button::secondary)
                        .on_press(Message::ToggleMaximize),
                ]
                .spacing(14)
                .align_y(Center),
            ]
            .spacing(8)
            .width(Fill),
        ]
        .spacing(24);

        let clip = column![
            row![
                text_input("Text to copy", &self.to_copy).on_input(Message::ToCopy),
                button("Copy").on_press(Message::Copy),
                button("Read the clipboard")
                    .style(button::secondary)
                    .on_press(Message::Paste),
            ]
            .spacing(10),
            text(match &self.pasted {
                Some(words) => {
                    let short: String = words.chars().take(120).collect();
                    format!("Clipboard holds: {short}")
                }
                None => "The clipboard is only read when you press the button.".to_owned(),
            })
            .style(text::secondary),
        ]
        .spacing(10);

        page(
            "Background work",
            "Tasks run slow work off to the side. Subscriptions deliver \
             timers and events for as long as they are wanted.",
            column![
                section("A task: one job, one result", quick),
                section("A task that reports progress and can be cancelled", download),
                section("Several tasks at once", trio),
                section("A timer subscription", watch),
                section("Keyboard and window events", events),
                section("Clipboard", clip),
            ]
            .spacing(16),
        )
    }
}

fn clock(elapsed: Duration) -> String {
    let tenths = elapsed.as_millis() / 100;
    format!("{:02}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

fn describe(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> String {
    let mut parts = Vec::new();
    if modifiers.control() {
        parts.push("Ctrl".to_owned());
    }
    if modifiers.alt() {
        parts.push("Alt".to_owned());
    }
    if modifiers.shift() {
        parts.push("Shift".to_owned());
    }
    if modifiers.logo() {
        parts.push(if cfg!(target_os = "macos") { "Cmd" } else { "Super" }.to_owned());
    }
    parts.push(match key {
        keyboard::Key::Character(character) => character.to_uppercase(),
        keyboard::Key::Named(named) => format!("{named:?}"),
        keyboard::Key::Unidentified => "an unknown key".to_owned(),
    });
    parts.join(" + ")
}
