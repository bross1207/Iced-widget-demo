//! A table, a list whose rows keep their identity, and a list that is only
//! rebuilt when its data changes.

use iced::widget::{
    button, checkbox, column, container, keyed_column, lazy, row, scrollable,
    table, text, text_input,
};
use iced::{Center, Element, Fill, Font, Right};

use crate::ui::{BOLD, note, page, section};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Running,
    Curtailed,
    Stopped,
}

impl Status {
    fn name(self) -> &'static str {
        match self {
            Status::Running => "Running",
            Status::Curtailed => "Curtailed",
            Status::Stopped => "Stopped",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Turbine {
    name: &'static str,
    site: &'static str,
    wind: f32,
    output: u32,
    status: Status,
}

/// Made-up readings, in the spirit of the turbine monitor.
fn fleet() -> Vec<Turbine> {
    let sites = ["Greer", "Asheville", "Charleston", "Savannah"];
    (1..=14)
        .map(|n| {
            let wind = 3.0 + ((n * 37) % 110) as f32 / 10.0;
            let status = match n % 7 {
                3 => Status::Stopped,
                5 => Status::Curtailed,
                _ => Status::Running,
            };
            let output = match status {
                Status::Stopped => 0,
                Status::Curtailed => (wind * 95.0) as u32,
                Status::Running => (wind * 190.0).min(2300.0) as u32,
            };
            Turbine {
                name: ["WT-01", "WT-02", "WT-03", "WT-04", "WT-05", "WT-06",
                       "WT-07", "WT-08", "WT-09", "WT-10", "WT-11", "WT-12",
                       "WT-13", "WT-14"][n - 1],
                site: sites[n % sites.len()],
                wind,
                output,
                status,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Name,
    Site,
    Wind,
    Output,
    Status,
}

#[derive(Debug, Clone)]
struct Job {
    id: u64,
    title: String,
    done: bool,
}

pub struct State {
    fleet: Vec<Turbine>,
    sort: SortBy,
    descending: bool,
    filter: String,
    selected: Option<&'static str>,
    jobs: Vec<Job>,
    next_job: u64,
    log_length: usize,
}

impl Default for State {
    fn default() -> Self {
        let jobs = ["Inspect blade bearing", "Replace nacelle filter", "Torque yaw bolts"]
            .into_iter()
            .enumerate()
            .map(|(id, title)| Job {
                id: id as u64,
                title: title.to_owned(),
                done: id == 0,
            })
            .collect();

        Self {
            fleet: fleet(),
            sort: SortBy::Name,
            descending: false,
            filter: String::new(),
            selected: None,
            jobs,
            next_job: 3,
            log_length: 500,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Sort(SortBy),
    Filter(String),
    Select(&'static str),
    JobDone(u64, bool),
    JobTitle(u64, String),
    JobUp(usize),
    JobDown(usize),
    JobRemove(u64),
    JobAdd,
    LogLonger,
    LogShorter,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Sort(by) => {
                if self.sort == by {
                    self.descending = !self.descending;
                } else {
                    self.sort = by;
                    self.descending = false;
                }
            }
            Message::Filter(filter) => self.filter = filter,
            Message::Select(name) => {
                self.selected = (self.selected != Some(name)).then_some(name);
            }
            Message::JobDone(id, done) => {
                if let Some(job) = self.jobs.iter_mut().find(|job| job.id == id) {
                    job.done = done;
                }
            }
            Message::JobTitle(id, title) => {
                if let Some(job) = self.jobs.iter_mut().find(|job| job.id == id) {
                    job.title = title;
                }
            }
            Message::JobUp(at) => {
                if at > 0 {
                    self.jobs.swap(at, at - 1);
                }
            }
            Message::JobDown(at) => {
                if at + 1 < self.jobs.len() {
                    self.jobs.swap(at, at + 1);
                }
            }
            Message::JobRemove(id) => self.jobs.retain(|job| job.id != id),
            Message::JobAdd => {
                self.jobs.push(Job {
                    id: self.next_job,
                    title: String::new(),
                    done: false,
                });
                self.next_job += 1;
            }
            Message::LogLonger => self.log_length += 500,
            Message::LogShorter => {
                self.log_length = self.log_length.saturating_sub(500).max(500);
            }
        }
    }

    fn visible(&self) -> Vec<&Turbine> {
        let needle = self.filter.trim().to_lowercase();
        let mut rows: Vec<&Turbine> = self
            .fleet
            .iter()
            .filter(|turbine| {
                needle.is_empty()
                    || turbine.name.to_lowercase().contains(&needle)
                    || turbine.site.to_lowercase().contains(&needle)
                    || turbine.status.name().to_lowercase().contains(&needle)
            })
            .collect();

        rows.sort_by(|a, b| {
            let order = match self.sort {
                SortBy::Name => a.name.cmp(b.name),
                SortBy::Site => a.site.cmp(b.site).then(a.name.cmp(b.name)),
                SortBy::Wind => a.wind.total_cmp(&b.wind),
                SortBy::Output => a.output.cmp(&b.output),
                SortBy::Status => a
                    .status
                    .name()
                    .cmp(b.status.name())
                    .then(a.name.cmp(b.name)),
            };
            if self.descending { order.reverse() } else { order }
        });

        rows
    }

    pub fn view(&self) -> Element<'_, Message> {
        let rows = self.visible();
        let shown = rows.len();
        let total_output: u32 = rows.iter().map(|turbine| turbine.output).sum();

        let header = |label: &'static str, by: SortBy| {
            let arrow = match (self.sort == by, self.descending) {
                (false, _) => "",
                (true, false) => "  ▲",
                (true, true) => "  ▼",
            };
            button(text!("{label}{arrow}").font(BOLD))
                .padding(0)
                .style(button::text)
                .on_press(Message::Sort(by))
        };
        let selected = self.selected;

        let fleet_table = table(
            [
                table::column(header("Turbine", SortBy::Name), |turbine: &Turbine| {
                    button(text(turbine.name).font(Font::MONOSPACE))
                        .padding([2, 8])
                        .style(if selected == Some(turbine.name) {
                            button::primary
                        } else {
                            button::subtle
                        })
                        .on_press(Message::Select(turbine.name))
                }),
                table::column(header("Site", SortBy::Site), |turbine: &Turbine| {
                    text(turbine.site)
                })
                .width(Fill),
                table::column(header("Wind, m/s", SortBy::Wind), |turbine: &Turbine| {
                    text!("{:.1}", turbine.wind).font(Font::MONOSPACE)
                })
                .align_x(Right),
                table::column(header("Output, kW", SortBy::Output), |turbine: &Turbine| {
                    text(turbine.output).font(Font::MONOSPACE)
                })
                .align_x(Right),
                table::column(header("Status", SortBy::Status), |turbine: &Turbine| {
                    text(turbine.status.name()).style(match turbine.status {
                        Status::Running => text::success,
                        Status::Curtailed => text::warning,
                        Status::Stopped => text::danger,
                    })
                }),
            ],
            rows,
        )
        .width(Fill)
        .padding_x(12)
        .padding_y(6);

        let fleet = column![
            row![
                text_input("Filter by turbine, site or status", &self.filter)
                    .on_input(Message::Filter)
                    .width(320),
                text!(
                    "{shown} of {} turbines, {total_output} kW in total",
                    self.fleet.len()
                )
                .style(text::secondary),
            ]
            .spacing(14)
            .align_y(Center),
            fleet_table,
            text(match selected
                .and_then(|name| self.fleet.iter().find(|turbine| turbine.name == name))
            {
                Some(turbine) => format!(
                    "{} at {}: {} in {:.1} m/s wind, producing {} kW.",
                    turbine.name,
                    turbine.site,
                    turbine.status.name().to_lowercase(),
                    turbine.wind,
                    turbine.output
                ),
                None => "Click a column heading to sort, and a turbine name to select it."
                    .to_owned(),
            }),
            note("The readings are made up."),
        ]
        .spacing(12);

        let last = self.jobs.len().saturating_sub(1);
        let jobs = column![
            keyed_column(self.jobs.iter().enumerate().map(|(at, job)| {
                (
                    job.id,
                    row![
                        checkbox(job.done)
                            .on_toggle(move |done| Message::JobDone(job.id, done)),
                        text_input("What needs doing?", &job.title)
                            .on_input(move |title| Message::JobTitle(job.id, title)),
                        button("Up")
                            .style(button::secondary)
                            .on_press_maybe((at > 0).then_some(Message::JobUp(at))),
                        button("Down")
                            .style(button::secondary)
                            .on_press_maybe((at < last).then_some(Message::JobDown(at))),
                        button("Remove")
                            .style(button::danger)
                            .on_press(Message::JobRemove(job.id)),
                    ]
                    .spacing(8)
                    .align_y(Center)
                    .into(),
                )
            }))
            .spacing(8),
            row![
                button("Add a job").on_press(Message::JobAdd),
                text!(
                    "{} of {} done",
                    self.jobs.iter().filter(|job| job.done).count(),
                    self.jobs.len()
                )
                .style(text::secondary),
            ]
            .spacing(14)
            .align_y(Center),
            note(
                "Each row is tied to its job's id, not its position. When \
                 rows are moved or removed, each text field keeps its own \
                 editing state instead of taking over its neighbour's."
            ),
        ]
        .spacing(12);

        let log = column![
            row![
                button("500 fewer")
                    .style(button::secondary)
                    .on_press_maybe((self.log_length > 500).then_some(Message::LogShorter)),
                button("500 more")
                    .style(button::secondary)
                    .on_press(Message::LogLonger),
                text!("{} lines", self.log_length),
            ]
            .spacing(10)
            .align_y(Center),
            container(
                scrollable(lazy(self.log_length, |length| {
                    column((1..=*length).map(|n| {
                        text(format!(
                            "{n:05}  WT-{:02}  rotor {:>5.1} rpm",
                            n % 14 + 1,
                            9.0 + (n as f32 * 0.37).sin() * 4.0
                        ))
                        .font(Font::MONOSPACE)
                        .size(13)
                        .into()
                    }))
                    .padding(10)
                    .width(Fill)
                }))
                .height(170),
            )
            .style(container::rounded_box),
            note(
                "This list sits inside `lazy`, keyed on its length. Its \
                 widgets are rebuilt only when the length changes, not on \
                 every redraw of the window."
            ),
        ]
        .spacing(12);

        page(
            "Data",
            "Showing records: a sortable table, an editable list, and a long \
             list that is cheap to keep on screen.",
            column![
                section("Table", fleet),
                section("Keyed list", jobs),
                section("Lazy list", log),
            ]
            .spacing(16),
        )
    }
}
