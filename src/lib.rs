//! Kubai Icons for Freya.
//!
//! Every icon of the [`layered`], [`duotone`] and [`line`] styles is available
//! through [`KubaiIcon`]. The defaults of every icon are set with
//! [`use_init_kubai_icons`].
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

    fn jump(&self, players: &mut Players, hovered: bool) {
        match self {
            Self::Layered { .. } => players.layered.jump(hovered),
            Self::Duotone { .. } => players.duotone.jump(hovered),
            Self::Line { .. } => players.line.reset(),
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

/// The default values of [`KubaiIcon`] when an icon sets none of them.
///
/// Provide it to the app with [`use_init_kubai_icons`].
#[derive(Clone, Debug, PartialEq)]
pub struct KubaiIconsConfig {
    color: Color,
    size: f32,
    animated: bool,
}

impl Default for KubaiIconsConfig {
    fn default() -> Self {
        Self {
            color: Color::BLACK,
            size: 24.,
            animated: false,
        }
    }
}

impl KubaiIconsConfig {
    /// The defaults: black icons of 24px with the hover motion off.
    pub fn new() -> Self {
        Self::default()
    }

    /// The icon color.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = color.into();
        self
    }

    /// The icon width and height in pixels.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Whether the icons play their hover motion.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

/// Provide the default [`KubaiIconsConfig`] to the icons below this component.
///
/// Returns the state of the configuration, so it can be changed later.
///
/// # Example
///
/// ```rust
/// use freya::prelude::*;
/// use kubai_icons_freya::{
///     KubaiIcon,
///     KubaiIconsConfig,
///     layered,
///     use_init_kubai_icons,
/// };
///
/// fn app() -> impl IntoElement {
///     use_init_kubai_icons(
///         KubaiIconsConfig::new()
///             .color((40, 40, 40))
///             .size(28.)
///             .animated(true),
///     );
///
///     KubaiIcon::layered(layered::folder())
/// }
/// ```
pub fn use_init_kubai_icons(config: KubaiIconsConfig) -> State<KubaiIconsConfig> {
    use_hook(|| {
        let state = State::create(config);
        provide_context(state);
        state
    })
}

/// Draws a Kubai icon.
///
/// Icons without an explicit option take its value from [`KubaiIconsConfig`],
/// or from the defaults when no configuration is provided.
#[derive(PartialEq)]
pub struct KubaiIcon {
    source: Source,
    color: Option<Color>,
    size: Option<f32>,
    animated: Option<bool>,
    key: DiffKey,
}

impl KubaiIcon {
    fn new(source: Source) -> Self {
        Self {
            source,
            color: None,
            size: None,
            animated: None,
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

    /// The color of the icon. Defaults to the configured color, black otherwise.
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The width and height of the icon in pixels.
    /// Defaults to the configured size, 24 otherwise.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Whether the icon plays its motion while hovered.
    /// Defaults to the configured value, `false` otherwise.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = Some(animated);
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
        let config = try_consume_context::<State<KubaiIconsConfig>>();
        let defaults = config
            .map(|config| config.read().clone())
            .unwrap_or_default();
        let color = self.color.unwrap_or(defaults.color);
        let size = self.size.unwrap_or(defaults.size);
        let animated = self.animated.unwrap_or(defaults.animated);
        let styled = Styled::new(source, color);

        let mut frame = use_state(|| styled.rest());
        let mut last = use_state(|| (source, color, animated));
        let mut players = use_state(Players::default);
        let mut playing = use_state(|| false);
        let mut task = use_state::<Option<TaskHandle>>(|| None);
        let start = use_hook(Instant::now);

        // Redraw the rest pose and reset the motion when the icon, its color or its motion changes.
        if *last.peek() != (source, color, animated) {
            last.set((source, color, animated));
            if let Some(task) = task.write().take() {
                task.cancel();
            }
            playing.set(false);
            players.set(Players::default());
            frame.set(styled.rest());
        }

        let mut viewer = SvgViewer::new(Bytes::from(frame.read().clone().into_bytes()))
            .width(Size::px(size))
            .height(Size::px(size));

        if animated {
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
        let animation_clock = AnimationClock::get();
        // A speed past the maximum means the app turned animations off.
        if animation_clock.speed() > AnimationClock::MAX_SPEED {
            styled.jump(&mut players.write(), hovered);
            let (next, _) = styled.frame(&players.read(), now());
            frame.set(next);
            return;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_black_24_static() {
        let config = KubaiIconsConfig::default();
        assert_eq!(config.color, Color::BLACK);
        assert_eq!(config.size, 24.);
        assert!(!config.animated);
    }
}
