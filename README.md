# Iced Gallery

A tour of the [iced](https://iced.rs) GUI toolkit for Rust: its widgets, layout,
themes, drawing and background work, in one app with a live theme switcher.
Built against iced 0.14.

**[Download for macOS](https://github.com/bross1207/Iced-widget-demo/releases/latest)**
(Apple silicon, macOS 11 or newer)

![The Themes page](assets/themes.png)

## Download

1. Get `Iced-Gallery-<version>.dmg` from the
   [latest release](https://github.com/bross1207/Iced-widget-demo/releases/latest).
2. Open it and drag Iced Gallery into Applications.
3. Start it from Launchpad or Spotlight.

The app is signed with a Developer ID and notarized by Apple, so it opens
with the usual "downloaded from the internet" prompt and nothing more. It
needs no account or setup, and it does not use the network.

There is no download for Intel Macs, Windows or Linux: on those, build it
from source as below (needs [Rust](https://rustup.rs)).

## Run it

From the project folder:

```sh
cargo run --release
```

The first build compiles iced and its GPU renderer, so it takes a few minutes.
Later builds take seconds.

To open on a particular page or theme:

```sh
cargo run --release -- --page drawing --theme "Tokyo Night"
```

Pages: `controls`, `entry`, `text`, `layout`, `data`, `panes`, `drawing`,
`media`, `overlays`, `background`, `themes`.

## Build it as a Mac app

    bash scripts/bundle-macos.sh             # builds target/release/bundle/Iced Gallery.app
    bash scripts/bundle-macos.sh --install   # also copies it into /Applications
    bash scripts/bundle-macos.sh --release   # also signs, notarizes and packs it as Iced-Gallery-<version>.dmg

The result is a normal macOS app with its own icon: open it from Launchpad
or Spotlight, or keep it in the Dock. Run the script again after changing the
code to rebuild it. The icon lives in `assets/` (`icon.png` is the 1024-pixel
master, `icon.icns` is what macOS uses).

`--release` is for publishing: it produces a disk image anyone can download
and open without a Gatekeeper warning. It needs an Apple Developer ID
certificate and the signing script in `~/dev/app_signing` (its README has
the one-time setup). The version in the file name comes from `Cargo.toml`.

## Changing the theme

- The picker at the top right lists "Follow system" and iced's 22 built-in themes.
- The `<` and `>` buttons beside it, or Cmd+[ and Cmd+] (Ctrl on Linux and
  Windows), step through them.
- The Themes page shows every theme side by side, the colors inside the one on
  screen, and a builder that makes a theme from six colors of your own.
- The Themes page also has a zoom setting for the whole window.

## What each page shows

| Page | Widgets and features |
|------|----------------------|
| Controls | button (seven styles, disabled), checkbox, radio, toggler, slider, vertical slider, progress bar, pick list, combo box, tooltip |
| Text entry | text input (plain, secure, submit on Enter, disabled), moving focus from code, text editor with syntax highlighting |
| Text | sizes, weights, theme colors, alignment and wrapping, other scripts, rich text with clickable spans, Markdown drawn live from an editor |
| Layout | row, column, spacing, padding, fixed / shrink / fill sizes, wrapping row, grid, stack, pin, float, responsive, scrollable (one and two directions, scroll from code), rule, space, container styles, a hand-written style with gradient and shadow |
| Data | table with sortable headings and a filter, keyed column, lazy |
| Panes | pane grid: split, resize, drag to rearrange, maximize, close |
| Drawing | canvas: an animated turbine, a live chart with a hover readout, drawing with the mouse, cached geometry |
| Media | image (fit, rotation, opacity, rounded corners, filtering), image viewer, SVG with tinting, QR code |
| Overlays and motion | a dialog and toasts built from a stack, tooltips in every position, hover, mouse area, sensor, eased animation |
| Background work | tasks (one result, progress with cancel, several at once), a timer subscription, keyboard and window events, clipboard |
| Themes | all built-in themes at once with `themer`, the palette, a custom theme, zoom |

![Controls](assets/controls.png)
![Drawing](assets/drawing.png)
![Data](assets/data.png)
![Overlays and motion](assets/overlays.png)

## How the code is laid out

iced follows the Elm pattern: the app has a state, a `view` that describes the
screen for that state, and an `update` that changes the state in response to a
`Message`. Nothing else changes the state.

- `src/main.rs` holds the application: the sidebar, the theme picker, and one
  `State` per page. It wraps each page's messages in its own.
- `src/pages/*.rs` is one file per page. Each has its own `State`, `Message`,
  `update` and `view`, so a page can be read on its own.
- `src/ui.rs` has the three small helpers every page uses for its heading,
  cards and notes.

Two things worth reading first:

- `pages/themes.rs` returns an `Action` from `update` to ask the application to
  change the theme. A page cannot reach the application's state; it can only ask.
- `pages/background.rs` shows `Task` (work that finishes) next to `Subscription`
  (events that keep arriving).

## Things iced 0.14 does not have

Found while building this, so you know before choosing it for a project:

- No dialog, toast, menu bar, tab bar, date picker or tree view widget. The
  dialog and toasts here are built from `stack`. The separate `iced_aw` crate adds
  many of these; whether it supports iced 0.14 yet was not checked here.
- No native file dialogs or system menus. Apps usually add the `rfd` crate for
  file dialogs.
- The text editor has no undo.
- Pressing a button takes keyboard focus away from a text field.
- Underlines and strikethroughs are misplaced in a rich-text line that mixes
  font sizes. The Text page keeps mixed sizes on their own line for that reason.
- iced has not reached 1.0, and its API still changes between releases.

## Renderers

iced draws with the GPU through `wgpu` (Metal on macOS) and falls back to a
software renderer, `tiny-skia`, when no GPU is available. To force the software
renderer:

```sh
ICED_BACKEND=tiny-skia cargo run --release
```

In the software renderer, images are not clipped to their box or given rounded
corners, and a rotated SVG is not drawn. The Media page shows all three
correctly with the GPU renderer.

## Notes

- All readings, turbine names and sites in the app are made up.
- The picture on the Media page is painted by the program; there are no image
  files to load.
- Nothing in the app uses the network. The clipboard is read only when you
  press "Read the clipboard".
