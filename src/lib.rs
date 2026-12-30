//! Kubai Icons for Freya.
//!
//! Every icon of the [`layered`], [`duotone`] and [`line`] styles is available
//! through [`KubaiIcon`].
//!
//! # Example
//!
//! ```rust
//! use freya::prelude::*;
//! use kubai_icons_freya::{
//!     KubaiIcon,
//!     layered,
//! };
//!
//! fn app() -> impl IntoElement {
//!     KubaiIcon::layered(layered::folder())
//!         .color((120, 50, 255))
//!         .size(32.)
//! }
//! ```

use std::time::Instant;

use freya::prelude::*;
pub use kubai_icons::{duotone, layered, line};

/// The icon and style a [`KubaiIcon`] draws.
#[derive(Clone, Copy)]
enum Source {
    Layered(&'static layered::Icon),
    Duotone(&'static duotone::Icon),
    Line(&'static line::Icon),
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Layered(a), Self::Layered(b)) => std::ptr::eq(*a, *b),
            (Self::Duotone(a), Self::Duotone(b)) => std::ptr::eq(*a, *b),
            (Self::Line(a), Self::Line(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// An icon ready to draw, with its paints.
#[derive(Clone)]
enum Styled {
    Layered {
        icon: &'static layered::Icon,
        paint: layered::Paint,
    },
    Duotone {
        icon: &'static duotone::Icon,
        paint: kubai_icons::Paint,
    },
    Line {
        look: line::Look<'static>,
        paint: kubai_icons::Paint,
    },
}

impl Styled {
    fn new(source: Source, color: Color) -> Self {
        let rgb = [color.r(), color.g(), color.b()];
        match source {
            Source::Layered(icon) => {
                let mut paint = layered::paint(rgb);
                paint.badge = icon.tone();
                Self::Layered { icon, paint }
            }
            Source::Duotone(icon) => Self::Duotone {
                icon,
                paint: duotone::paint(rgb),
            },
            Source::Line(icon) => {
                let mut paint = line::paint(rgb);
                if let Some(tone) = icon.tone() {
                    paint.badge = tone.to_string();
                }
                Self::Line {
                    look: icon.look(line::Variant::default(), line::REGULAR_WIDTH),
                    paint,
                }
            }
        }
    }

    fn rest(&self) -> String {
        match self {
            Self::Layered { icon, paint } => icon.svg(paint),
            Self::Duotone { icon, paint } => icon.svg(paint),
            Self::Line { look, paint } => look.svg(paint),
        }
    }

    fn hover(&self, players: &mut Players, hovered: bool, now: f64) {
        match self {
            Self::Layered { icon, .. } => players.layered.hover(icon, hovered, now),
            Self::Duotone { icon, .. } => players.duotone.hover(icon, hovered, now),
            Self::Line { look, .. } => players.line.hover(*look, hovered, now),
        }
    }

    fn frame(&self, players: &Players, now: f64) -> (String, bool) {
        match self {
            Self::Layered { icon, paint } => players.layered.frame(icon, now, paint),
            Self::Duotone { icon, paint } => players.duotone.frame(icon, now, paint),
            Self::Line { look, paint } => players.line.frame(*look, now, paint),
        }
    }
}

/// The motion state of the icon on screen.
#[derive(Clone, Default)]
struct Players {
    layered: layered::Player,
    duotone: duotone::Player,
    line: line::Player,
}

/// Draws a Kubai icon.
///
/// The hover motion of the icon is off by default, enable it with [`Self::animated`].
#[derive(PartialEq)]
pub struct KubaiIcon {
    source: Source,
    color: Option<Color>,
    size: f32,
    animated: bool,
    key: DiffKey,
}

impl KubaiIcon {
    const DEFAULT_SIZE: f32 = 24.;

    fn new(source: Source) -> Self {
        Self {
            source,
            color: None,
            size: Self::DEFAULT_SIZE,
            animated: false,
            key: DiffKey::None,
        }
    }

    /// A layered icon, such as `layered::folder()`.
    pub fn layered(icon: &'static layered::Icon) -> Self {
        Self::new(Source::Layered(icon))
    }

    /// A two-tone icon, such as `duotone::camera()`.
    pub fn duotone(icon: &'static duotone::Icon) -> Self {
        Self::new(Source::Duotone(icon))
    }

    /// A line icon, such as `line::lock()`.
    pub fn line(icon: &'static line::Icon) -> Self {
        Self::new(Source::Line(icon))
    }

    /// The color of the icon. Defaults to the theme text color.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The width and height of the icon in pixels. Defaults to 24.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Whether the icon plays its motion while hovered. Defaults to `false`.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

impl KeyExt for KubaiIcon {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for KubaiIcon {
    fn render(&self) -> impl IntoElement {
        let source = self.source;
        let color = self
            .color
            .unwrap_or_else(|| get_theme_or_default().read().color(ColorRole::TextPrimary));
        let styled = Styled::new(source, color);

        let mut frame = use_state(|| styled.rest());
        let mut last = use_state(|| (source, color));
        let mut players = use_state(Players::default);
        let mut playing = use_state(|| false);
        let mut task = use_state::<Option<TaskHandle>>(|| None);
        let start = use_hook(Instant::now);

        // Redraw the rest pose and reset the motion when the icon or its color changes.
        if *last.peek() != (source, color) {
            last.set((source, color));
            if let Some(task) = task.write().take() {
                task.cancel();
            }
            playing.set(false);
            players.set(Players::default());
            frame.set(styled.rest());
        }

        let mut viewer = SvgViewer::new(Bytes::from(frame.read().clone().into_bytes()))
            .width(Size::px(self.size))
            .height(Size::px(self.size));

        if self.animated {
            viewer = viewer
                .asset_age(AssetAge::zero())
                .on_pointer_enter(hover_handler(
                    styled.clone(),
                    players,
                    frame,
                    playing,
                    task,
                    start,
                    true,
                ))
                .on_pointer_leave(hover_handler(
                    styled, players, frame, playing, task, start, false,
                ));
        }

        viewer
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}

/// Update the hover state and start the frame loop when the icon was still.
fn hover_handler(
    styled: Styled,
    mut players: State<Players>,
    mut frame: State<String>,
    mut playing: State<bool>,
    mut task: State<Option<TaskHandle>>,
    start: Instant,
    hovered: bool,
) -> EventHandler<Event<PointerEventData>> {
    EventHandler::new_current(move |_| {
        let now = || start.elapsed().as_secs_f64() * 1000.;
        styled.hover(&mut players.write(), hovered, now());
        if *playing.peek() {
            return;
        }
        playing.set(true);

        let styled = styled.clone();
        let handle = spawn(async move {
            let ticker = RenderingTicker::get();
            let platform = Platform::get().current_window();
            platform.request_redraw();
            loop {
                ticker.tick().await;
                let now = start.elapsed().as_secs_f64() * 1000.;
                let (next, more) = styled.frame(&players.read(), now);
                frame.set(next);
                if !more {
                    break;
                }
                platform.request_redraw();
            }
            playing.set(false);
            task.set(None);
        });
        task.set(Some(handle));
    })
}
