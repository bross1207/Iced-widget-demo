//! The canvas: free drawing with paths, text and transforms.
//!
//! A canvas is given a `Program`, which is asked to draw into a frame and
//! may react to mouse events itself. The three programs here cover the
//! common cases: animation, a chart with a hover readout, and drawing with
//! the mouse.

use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use iced::mouse;
use iced::widget::canvas::{self, Canvas, Frame, Path, Stroke};
use iced::widget::{button, column, row, slider, text};
use iced::{
    Center, Color, Element, Fill, Point, Rectangle, Renderer, Size,
    Subscription, Theme, Vector, border, time, window,
};

use crate::ui::{note, page, section};

const HISTORY: usize = 150;
const RATED_RPM: f32 = 15.0;
const RATED_KW: f32 = 2300.0;

pub struct State {
    rpm: f32,
    angle: f32,
    last_frame: Option<Instant>,
    output: VecDeque<f32>,
    noise: u32,
    strokes: Vec<Vec<Point>>,
    finished: canvas::Cache,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rpm: 11.0,
            angle: 0.4,
            last_frame: None,
            output: VecDeque::with_capacity(HISTORY),
            noise: 0x2545_f491,
            strokes: Vec::new(),
            finished: canvas::Cache::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Rpm(f32),
    Frame(Instant),
    Sample,
    Stroke(Vec<Point>),
    Undo,
    Clear,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Rpm(rpm) => self.rpm = rpm,
            Message::Frame(now) => {
                if let Some(last) = self.last_frame {
                    // Cap the step so that a pause (window hidden, another
                    // page shown) does not turn into one big jump.
                    let elapsed = (now - last).as_secs_f32().min(0.1);
                    self.angle =
                        (self.angle + self.rpm / 60.0 * TAU * elapsed) % TAU;
                }
                self.last_frame = Some(now);
            }
            Message::Sample => {
                // Output rises with the cube of rotor speed, plus some
                // jitter from a small pseudo-random generator.
                self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let jitter = (self.noise >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                let share = (self.rpm / RATED_RPM).powi(3).min(1.0);
                let kw = (RATED_KW * share * (1.0 + jitter * 0.12)).max(0.0);

                if self.output.len() == HISTORY {
                    self.output.pop_front();
                }
                self.output.push_back(kw);
            }
            Message::Stroke(points) => {
                self.strokes.push(points);
                self.finished.clear();
            }
            Message::Undo => {
                self.strokes.pop();
                self.finished.clear();
            }
            Message::Clear => {
                self.strokes.clear();
                self.finished.clear();
            }
        }
    }

    /// Only asked for while this page is on screen, so nothing animates in
    /// the background.
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            // One message per screen refresh.
            window::frames().map(Message::Frame),
            time::every(Duration::from_millis(100)).map(|_| Message::Sample),
        ])
    }

    /// Forget the frame clock when the page is left, so returning to it
    /// starts smoothly.
    pub fn pause(&mut self) {
        self.last_frame = None;
    }

    pub fn view(&self) -> Element<'_, Message> {
        let latest = self.output.back().copied().unwrap_or(0.0);

        let turbine = row![
            Canvas::new(Turbine { angle: self.angle })
                .width(300)
                .height(300),
            column![
                text("Rotor speed"),
                slider(0.0..=20.0, self.rpm, Message::Rpm).step(0.1_f32),
                text!("{:.1} rpm", self.rpm).size(28),
                text!("{latest:.0} kW").size(28).style(text::primary),
                note(
                    "The blades are one shape drawn three times with the \
                     frame rotated. The angle advances once per screen \
                     refresh, by the time since the last one."
                ),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(24)
        .align_y(Center);

        let chart = column![
            Canvas::new(Chart {
                samples: &self.output
            })
            .width(Fill)
            .height(200),
            note(
                "Output over the last 15 seconds, sampled ten times a \
                 second. Move the pointer over the chart to read a value."
            ),
        ]
        .spacing(10);

        let sketch = column![
            Canvas::new(Sketch {
                strokes: &self.strokes,
                finished: &self.finished,
            })
            .width(Fill)
            .height(220),
            row![
                button("Undo")
                    .style(button::secondary)
                    .on_press_maybe((!self.strokes.is_empty()).then_some(Message::Undo)),
                button("Clear")
                    .style(button::secondary)
                    .on_press_maybe((!self.strokes.is_empty()).then_some(Message::Clear)),
                text(match self.strokes.len() {
                    1 => "1 stroke".to_owned(),
                    count => format!("{count} strokes"),
                })
                .style(text::secondary),
            ]
            .spacing(10)
            .align_y(Center),
            note(
                "Press and drag to draw. The stroke in progress lives in \
                 the canvas; finished strokes are sent to the page as a \
                 message and kept in a cache that is redrawn only when \
                 they change."
            ),
        ]
        .spacing(10);

        page(
            "Drawing",
            "The canvas widget draws whatever you describe with paths. \
             Colors are read from the active theme.",
            column![
                section("Animation", turbine),
                section("A live chart", chart),
                section("Drawing with the mouse", sketch),
            ]
            .spacing(16),
        )
    }
}

struct Turbine {
    angle: f32,
}

impl<Message> canvas::Program<Message> for Turbine {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let palette = theme.extended_palette();
        let mut frame = Frame::new(renderer, bounds.size());
        let size = bounds.width.min(bounds.height);
        let hub = Point::new(bounds.width / 2.0, size * 0.42);
        let blade = size * 0.36;

        // Backdrop and ground.
        frame.fill(
            &Path::rounded_rectangle(Point::ORIGIN, bounds.size(), 10.0.into()),
            palette.background.weak.color,
        );
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(0.0, bounds.height - 22.0),
                Size::new(bounds.width, 22.0),
                border::Radius::default().bottom(10),
            ),
            palette.success.weak.color,
        );

        // Tower: wider at the base than at the top.
        let tower = Path::new(|path| {
            path.move_to(Point::new(hub.x - 5.0, hub.y));
            path.line_to(Point::new(hub.x + 5.0, hub.y));
            path.line_to(Point::new(hub.x + 11.0, bounds.height - 22.0));
            path.line_to(Point::new(hub.x - 11.0, bounds.height - 22.0));
            path.close();
        });
        frame.fill(&tower, palette.background.strongest.color);

        // Swept circle, drawn faintly.
        frame.stroke(
            &Path::circle(hub, blade),
            Stroke::default()
                .with_width(1.0)
                .with_color(palette.background.strong.color),
        );

        // One blade, pointing up from the origin.
        let shape = Path::new(|path| {
            path.move_to(Point::new(-5.0, 0.0));
            path.quadratic_curve_to(
                Point::new(-13.0, -blade * 0.35),
                Point::new(-1.5, -blade),
            );
            path.line_to(Point::new(1.5, -blade));
            path.quadratic_curve_to(
                Point::new(7.0, -blade * 0.4),
                Point::new(5.0, 0.0),
            );
            path.close();
        });

        frame.with_save(|frame| {
            frame.translate(Vector::new(hub.x, hub.y));
            frame.rotate(self.angle);

            for _ in 0..3 {
                frame.fill(&shape, palette.primary.base.color);
                frame.rotate(TAU / 3.0);
            }
        });

        frame.fill(&Path::circle(hub, 9.0), palette.primary.strong.color);
        frame.fill(&Path::circle(hub, 3.0), palette.background.base.color);

        vec![frame.into_geometry()]
    }
}

struct Chart<'a> {
    samples: &'a VecDeque<f32>,
}

impl<Message> canvas::Program<Message> for Chart<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        // The hover readout is drawn from the pointer position, so ask for a
        // redraw whenever the pointer moves over the chart.
        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. })
                if cursor.is_over(bounds) =>
            {
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let palette = theme.extended_palette();
        let mut frame = Frame::new(renderer, bounds.size());

        let left = 52.0;
        let top = 10.0;
        let width = bounds.width - left - 12.0;
        let height = bounds.height - top - 12.0;
        let top_value = 2500.0;
        let x_of = |index: usize| left + width * index as f32 / (HISTORY - 1) as f32;
        let y_of = |kw: f32| top + height * (1.0 - (kw / top_value).clamp(0.0, 1.0));
        let label = |content: String, position: Point, color: Color| canvas::Text {
            content,
            position,
            color,
            size: 12.0.into(),
            ..canvas::Text::default()
        };

        frame.fill(
            &Path::rounded_rectangle(Point::ORIGIN, bounds.size(), 8.0.into()),
            palette.background.weak.color,
        );

        // Horizontal grid lines with their values.
        for step in 0..=5 {
            let kw = top_value * step as f32 / 5.0;
            let y = y_of(kw);
            frame.stroke(
                &Path::line(Point::new(left, y), Point::new(left + width, y)),
                Stroke::default()
                    .with_width(1.0)
                    .with_color(palette.background.strong.color),
            );
            frame.fill_text(label(
                format!("{kw:.0}"),
                Point::new(8.0, y - 7.0),
                palette.background.base.text.scale_alpha(0.7),
            ));
        }

        if self.samples.len() > 1 {
            // New samples enter at the right-hand edge.
            let first = HISTORY - self.samples.len();
            let points = self
                .samples
                .iter()
                .enumerate()
                .map(|(i, kw)| Point::new(x_of(first + i), y_of(*kw)));

            let line = Path::new(|path| {
                for (i, point) in points.clone().enumerate() {
                    if i == 0 {
                        path.move_to(point);
                    } else {
                        path.line_to(point);
                    }
                }
            });
            let area = Path::new(|path| {
                path.move_to(Point::new(x_of(first), y_of(0.0)));
                for point in points.clone() {
                    path.line_to(point);
                }
                path.line_to(Point::new(x_of(HISTORY - 1), y_of(0.0)));
                path.close();
            });

            frame.fill(&area, palette.primary.base.color.scale_alpha(0.18));
            frame.stroke(
                &line,
                Stroke::default()
                    .with_width(2.0)
                    .with_color(palette.primary.base.color),
            );

            // Hover readout: the sample nearest the pointer.
            if let Some(pointer) = cursor.position_in(bounds) {
                let slot = ((pointer.x - left) / width * (HISTORY - 1) as f32)
                    .round()
                    .clamp(first as f32, (HISTORY - 1) as f32)
                    as usize;
                let kw = self.samples[slot - first];
                let at = Point::new(x_of(slot), y_of(kw));
                let seconds = (HISTORY - 1 - slot) as f32 / 10.0;

                frame.stroke(
                    &Path::line(
                        Point::new(at.x, top),
                        Point::new(at.x, top + height),
                    ),
                    Stroke::default()
                        .with_width(1.0)
                        .with_color(palette.background.strongest.color),
                );
                frame.fill(&Path::circle(at, 4.5), palette.primary.strong.color);

                let words = format!("{kw:.0} kW, {seconds:.1} s ago");
                let right_side = at.x < left + width - 150.0;
                frame.fill_text(canvas::Text {
                    align_x: if right_side {
                        text::Alignment::Left
                    } else {
                        text::Alignment::Right
                    },
                    size: 13.0.into(),
                    ..label(
                        words,
                        Point::new(
                            if right_side { at.x + 10.0 } else { at.x - 10.0 },
                            // Keep the words clear of the line itself.
                            if at.y < top + height / 2.0 {
                                top + height - 22.0
                            } else {
                                top + 4.0
                            },
                        ),
                        palette.background.base.text,
                    )
                });
            }
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

struct Sketch<'a> {
    strokes: &'a [Vec<Point>],
    finished: &'a canvas::Cache,
}

impl canvas::Program<Message> for Sketch<'_> {
    /// The stroke being drawn right now, if the button is down.
    type State = Option<Vec<Point>>;

    fn update(
        &self,
        current: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let start = cursor.position_in(bounds)?;
                *current = Some(vec![start]);
                Some(canvas::Action::request_redraw().and_capture())
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let stroke = current.as_mut()?;
                let position = cursor.position_from(bounds.position())?;
                // Keep the stroke inside the drawing area.
                stroke.push(Point::new(
                    position.x.clamp(0.0, bounds.width),
                    position.y.clamp(0.0, bounds.height),
                ));
                Some(canvas::Action::request_redraw().and_capture())
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let stroke = current.take()?;
                Some(canvas::Action::publish(Message::Stroke(stroke)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        current: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let palette = theme.extended_palette();
        let pen = |color: Color| {
            Stroke::default()
                .with_width(3.0)
                .with_color(color)
                .with_line_cap(canvas::LineCap::Round)
                .with_line_join(canvas::LineJoin::Round)
        };

        let finished = self.finished.draw(renderer, bounds.size(), |frame| {
            frame.fill(
                &Path::rounded_rectangle(Point::ORIGIN, frame.size(), 8.0.into()),
                palette.background.weak.color,
            );

            if self.strokes.is_empty() {
                frame.fill_text(canvas::Text {
                    content: "Draw here".to_owned(),
                    position: frame.center(),
                    color: palette.background.base.text.scale_alpha(0.45),
                    size: 18.0.into(),
                    align_x: text::Alignment::Center,
                    align_y: iced::alignment::Vertical::Center,
                    ..canvas::Text::default()
                });
            }

            for stroke in self.strokes {
                frame.stroke(&polyline(stroke), pen(palette.primary.base.color));
            }
        });

        let mut live = Frame::new(renderer, bounds.size());
        if let Some(stroke) = current {
            live.stroke(&polyline(stroke), pen(palette.danger.base.color));
        }

        vec![finished, live.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _current: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

fn polyline(points: &[Point]) -> Path {
    Path::new(|path| {
        let mut points = points.iter().copied();
        if let Some(first) = points.next() {
            path.move_to(first);
            // A click without a drag still leaves a dot.
            path.line_to(Point::new(first.x + 0.1, first.y));
        }
        for point in points {
            path.line_to(point);
        }
    })
}
