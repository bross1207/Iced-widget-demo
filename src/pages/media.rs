//! Pictures: bitmap images, vector images and QR codes.

use iced::widget::{
    checkbox, column, container, iced as iced_logo, image, pick_list, qr_code,
    row, slider, svg, text, text_input,
};
use iced::{Center, ContentFit, Element, Fill, Radians, Theme};

use crate::ui::{note, page, section};

const PICTURE_WIDTH: u32 = 320;
const PICTURE_HEIGHT: u32 = 200;

/// A small vector drawing, kept in the program itself.
const TURBINE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
  <path d="M47 46 L53 46 L56 96 L44 96 Z" fill="#000"/>
  <g fill="#000">
    <path d="M50 44 C44 30 47 14 50 4 C53 14 56 30 50 44 Z"/>
    <path d="M50 44 C44 30 47 14 50 4 C53 14 56 30 50 44 Z" transform="rotate(120 50 44)"/>
    <path d="M50 44 C44 30 47 14 50 4 C53 14 56 30 50 44 Z" transform="rotate(240 50 44)"/>
  </g>
  <circle cx="50" cy="44" r="5" fill="#000"/>
</svg>"##;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Contain,
    Cover,
    Stretch,
    Original,
}

impl Fit {
    const ALL: [Fit; 4] = [Fit::Contain, Fit::Cover, Fit::Stretch, Fit::Original];
}

impl std::fmt::Display for Fit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Fit::Contain => "Fit inside",
            Fit::Cover => "Cover, cropping",
            Fit::Stretch => "Stretch",
            Fit::Original => "Original size",
        })
    }
}

impl From<Fit> for ContentFit {
    fn from(fit: Fit) -> Self {
        match fit {
            Fit::Contain => ContentFit::Contain,
            Fit::Cover => ContentFit::Cover,
            Fit::Stretch => ContentFit::Fill,
            Fit::Original => ContentFit::None,
        }
    }
}

pub struct State {
    picture: image::Handle,
    vector: svg::Handle,
    fit: Fit,
    turn: f32,
    opacity: f32,
    corner: f32,
    smooth: bool,
    tint: bool,
    spin: f32,
    words: String,
    code: Option<qr_code::Data>,
}

impl Default for State {
    fn default() -> Self {
        let words = "https://iced.rs".to_owned();

        Self {
            picture: image::Handle::from_rgba(PICTURE_WIDTH, PICTURE_HEIGHT, picture()),
            vector: svg::Handle::from_memory(TURBINE_SVG),
            fit: Fit::Contain,
            turn: 0.0,
            opacity: 1.0,
            corner: 12.0,
            smooth: true,
            tint: true,
            spin: 0.0,
            code: qr_code::Data::new(&words).ok(),
            words,
        }
    }
}

/// Paints the picture in code, pixel by pixel, so the project needs no image
/// file: hills under a sky with a sun.
fn picture() -> Vec<u8> {
    let (width, height) = (PICTURE_WIDTH as f32, PICTURE_HEIGHT as f32);
    let mut pixels = Vec::with_capacity((PICTURE_WIDTH * PICTURE_HEIGHT * 4) as usize);

    for row in 0..PICTURE_HEIGHT {
        for column in 0..PICTURE_WIDTH {
            let (x, y) = (column as f32 / width, row as f32 / height);
            let far = 0.62 + 0.07 * (x * 7.0).sin() + 0.03 * (x * 17.0 + 1.0).sin();
            let near = 0.78 + 0.08 * (x * 4.0 + 2.0).sin();
            let sun = ((x - 0.74).powi(2) * (width / height).powi(2) + (y - 0.27).powi(2)).sqrt();

            let color = if y > near {
                [46.0, 110.0, 72.0]
            } else if y > far {
                [86.0, 148.0, 104.0]
            } else if sun < 0.11 {
                [255.0, 226.0, 140.0]
            } else {
                let glow = (1.0 - (sun - 0.11) * 3.0).clamp(0.0, 1.0) * 60.0;
                [
                    92.0 + 110.0 * y + glow,
                    158.0 + 70.0 * y + glow * 0.6,
                    228.0 - 20.0 * y,
                ]
            };

            pixels.extend(color.map(|channel| channel.clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }

    pixels
}

#[derive(Debug, Clone)]
pub enum Message {
    Fit(Fit),
    Turn(f32),
    Opacity(f32),
    Corner(f32),
    Smooth(bool),
    Tint(bool),
    Spin(f32),
    Words(String),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Fit(fit) => self.fit = fit,
            Message::Turn(turn) => self.turn = turn,
            Message::Opacity(opacity) => self.opacity = opacity,
            Message::Corner(corner) => self.corner = corner,
            Message::Smooth(smooth) => self.smooth = smooth,
            Message::Tint(tint) => self.tint = tint,
            Message::Spin(spin) => self.spin = spin,
            Message::Words(words) => {
                // Encoding fails when the text is too long for a QR code.
                self.code = qr_code::Data::new(&words).ok();
                self.words = words;
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let filter = if self.smooth {
            image::FilterMethod::Linear
        } else {
            image::FilterMethod::Nearest
        };

        let pictures = row![
            column![
                container(
                    image(&self.picture)
                        .width(Fill)
                        .height(Fill)
                        .content_fit(self.fit.into())
                        .rotation(Radians(self.turn.to_radians()))
                        .opacity(self.opacity)
                        .border_radius(self.corner)
                        .filter_method(filter),
                )
                .width(Fill)
                .height(250)
                .padding(8)
                .style(container::rounded_box),
                note("An image widget. The picture is 320 by 200 pixels and is painted by the program at startup."),
            ]
            .spacing(8)
            .width(Fill),
            column![
                labelled("Fit", pick_list(Fit::ALL, Some(self.fit), Message::Fit).width(Fill)),
                labelled("Turn", slider(-180.0..=180.0, self.turn, Message::Turn)),
                labelled("Opacity", slider(0.0..=1.0, self.opacity, Message::Opacity).step(0.01_f32)),
                labelled("Corners", slider(0.0..=60.0, self.corner, Message::Corner)),
                checkbox(self.smooth)
                    .label("Smooth when enlarged")
                    .on_toggle(Message::Smooth),
            ]
            .spacing(12)
            .width(300),
        ]
        .spacing(24);

        let zoom = column![
            container(
                image::viewer(self.picture.clone())
                    .width(Fill)
                    .height(Fill)
                    .filter_method(filter)
                    .max_scale(12.0),
            )
            .width(Fill)
            .height(230)
            .style(container::rounded_box),
            note("An image viewer: scroll over it to zoom, then drag to move around."),
        ]
        .spacing(8);

        let tint = self.tint;
        let vectors = row![
            column![
                row![
                    vector(&self.vector, 40.0, self.spin, tint),
                    vector(&self.vector, 80.0, self.spin, tint),
                    vector(&self.vector, 160.0, self.spin, tint),
                ]
                .spacing(20)
                .align_y(Center),
                note("One SVG drawn at three sizes. It stays sharp because it is redrawn, not stretched."),
            ]
            .spacing(8)
            .width(Fill),
            column![
                checkbox(self.tint)
                    .label("Tint with the theme's primary color")
                    .on_toggle(Message::Tint),
                labelled("Turn", slider(0.0..=360.0, self.spin, Message::Spin)),
                iced_logo(18),
                note("The line above is a built-in widget that draws the iced logo."),
            ]
            .spacing(12)
            .width(300),
        ]
        .spacing(24)
        .align_y(Center);

        let code = row![
            match &self.code {
                Some(code) => Element::from(qr_code(code).cell_size(5)),
                None => container(text("Too long to encode").style(text::danger))
                    .center(180)
                    .into(),
            },
            column![
                text_input("Text or a web address", &self.words)
                    .on_input(Message::Words),
                text!("{} characters", self.words.chars().count())
                    .style(text::secondary),
                note("The code is made on this computer as you type. Nothing is sent anywhere."),
            ]
            .spacing(10)
            .width(Fill),
        ]
        .spacing(24)
        .align_y(Center);

        page(
            "Media",
            "Bitmap images, a zoomable viewer, vector images and QR codes.",
            column![
                section("Image", pictures),
                section("Image viewer", zoom),
                section("SVG", vectors),
                section("QR code", code),
            ]
            .spacing(16),
        )
    }
}

fn vector<'a>(
    handle: &svg::Handle,
    size: f32,
    degrees: f32,
    tint: bool,
) -> Element<'a, Message> {
    svg(handle.clone())
        .width(size)
        .height(size)
        .rotation(Radians(degrees.to_radians()))
        .style(move |theme: &Theme, _status| svg::Style {
            // Without a tint, use the theme's text color, so the drawing
            // stays visible on dark themes.
            color: Some(if tint {
                theme.palette().primary
            } else {
                theme.palette().text
            }),
        })
        .into()
}

fn labelled<'a>(
    label: &'a str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![text(label).width(70), control.into()]
        .spacing(10)
        .align_y(Center)
        .into()
}
