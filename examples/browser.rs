#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;
use kubai_icons_freya::{KubaiIcon, KubaiVariant, duotone, layered, line};

const COLUMNS: usize = 8;
const ROW_HEIGHT: f32 = 108.;

const PALETTE: [Color; 8] = [
    Color::from_rgb(20, 20, 20),
    Color::from_rgb(83, 147, 255),
    Color::from_rgb(130, 80, 255),
    Color::from_rgb(235, 60, 140),
    Color::from_rgb(255, 130, 50),
    Color::from_rgb(40, 180, 110),
    Color::from_rgb(100, 116, 139),
    Color::from_rgb(20, 60, 130),
];

const RESERVED: [&str; 53] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "paint", "priv",
    "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Layered,
    Duotone,
    Line,
}

impl Style {
    fn index(self) -> usize {
        match self {
            Self::Layered => 0,
            Self::Duotone => 1,
            Self::Line => 2,
        }
    }
}

#[derive(Clone, Copy)]
enum IconSource {
    Layered(&'static str, fn() -> &'static layered::Icon),
    Duotone(&'static str, fn() -> &'static duotone::Icon),
    Line(&'static str, fn() -> &'static line::Icon),
}

impl IconSource {
    fn name(self) -> &'static str {
        match self {
            Self::Layered(name, _) | Self::Duotone(name, _) | Self::Line(name, _) => name,
        }
    }

    fn code(self) -> String {
        let module = match self {
            Self::Layered(..) => "layered",
            Self::Duotone(..) => "duotone",
            Self::Line(..) => "line",
        };
        format!("{module}::{}()", rust_name(self.name()))
    }
}

impl PartialEq for IconSource {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other) && self.name() == other.name()
    }
}

#[derive(Clone, PartialEq)]
struct ViewData {
    icons: Vec<IconSource>,
    color: Color,
    size: f32,
    variant: KubaiVariant,
    selected: bool,
}

fn catalog(style: Style) -> Vec<IconSource> {
    match style {
        Style::Layered => layered::ALL
            .iter()
            .map(|&(name, icon)| IconSource::Layered(name, icon))
            .collect(),
        Style::Duotone => duotone::ALL
            .iter()
            .map(|&(name, icon)| IconSource::Duotone(name, icon))
            .collect(),
        Style::Line => line::ALL
            .iter()
            .map(|&(name, icon)| IconSource::Line(name, icon))
            .collect(),
    }
}

fn rust_name(name: &str) -> String {
    let snake = name.replace('-', "_");
    let snake = if snake.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{snake}")
    } else {
        snake
    };
    if RESERVED.contains(&snake.as_str()) {
        format!("{snake}_")
    } else {
        snake
    }
}

fn pretty_name(name: &str) -> String {
    let spaced = name.replace('-', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_title("Kubai Icons")
                .with_size(1100., 760.),
        ),
    )
}

fn app() -> impl IntoElement {
    let catalogs = use_state(|| {
        [
            catalog(Style::Layered),
            catalog(Style::Duotone),
            catalog(Style::Line),
        ]
    });
    let query = use_state(String::new);
    let style = use_state(|| Style::Layered);
    let layered_variant = use_state(|| layered::Variant::Color);
    let line_variant = use_state(|| line::Variant::Outline);
    let selected = use_state(|| false);
    let color = use_state(|| Color::BLACK);
    let size = use_state(|| 32usize);
    let copied = use_state(String::new);
    let scroll_controller = use_scroll_controller(ScrollConfig::default);

    let current_style = *style.read();
    let search = query.read().trim().to_ascii_lowercase();
    use_side_effect_with_deps(&(search.clone(), current_style.index()), move |_| {
        let mut scroll_controller = scroll_controller;
        let _ = scroll_controller.scroll_to_y(0.);
    });
    let filtered: Vec<IconSource> = {
        let catalogs = catalogs.read();
        catalogs[current_style.index()]
            .iter()
            .copied()
            .filter(|source| source.name().contains(&search))
            .collect()
    };
    let variant = match current_style {
        Style::Layered => KubaiVariant::from(*layered_variant.read()),
        Style::Duotone => KubaiVariant::Color,
        Style::Line => KubaiVariant::from(*line_variant.read()),
    };
    let data = ViewData {
        icons: filtered,
        color: *color.read(),
        size: *size.read() as f32,
        variant,
        selected: *selected.read(),
    };
    let count = data.icons.len();
    let rows = count.div_ceil(COLUMNS);
    let current_color = data.color;
    let current_selected = data.selected;
    let current_size = *size.read();
    let copied_text = copied.read().clone();

    let swatches = segment(
        PALETTE
            .into_iter()
            .map(|swatch_color| swatch(swatch_color, swatch_color == current_color, color))
            .collect(),
    );
    let style_tabs = segment(vec![
        tab(
            "Layered",
            current_style == Style::Layered,
            true,
            style,
            Style::Layered,
        ),
        tab(
            "Two-tone",
            current_style == Style::Duotone,
            true,
            style,
            Style::Duotone,
        ),
        tab(
            "Line",
            current_style == Style::Line,
            true,
            style,
            Style::Line,
        ),
    ]);
    let variant_tabs = match current_style {
        Style::Layered => segment(vec![
            tab(
                "Color",
                *layered_variant.read() == layered::Variant::Color,
                true,
                layered_variant,
                layered::Variant::Color,
            ),
            tab(
                "Soft",
                *layered_variant.read() == layered::Variant::Soft,
                true,
                layered_variant,
                layered::Variant::Soft,
            ),
        ]),
        Style::Line => segment(vec![
            tab(
                "Outline",
                *line_variant.read() == line::Variant::Outline,
                true,
                line_variant,
                line::Variant::Outline,
            ),
            tab(
                "LineDuo",
                *line_variant.read() == line::Variant::LineDuo,
                true,
                line_variant,
                line::Variant::LineDuo,
            ),
            tab(
                "Fill",
                *line_variant.read() == line::Variant::Fill,
                true,
                line_variant,
                line::Variant::Fill,
            ),
            tab(
                "SolidTint",
                *line_variant.read() == line::Variant::SolidTint,
                true,
                line_variant,
                line::Variant::SolidTint,
            ),
        ]),
        Style::Duotone => rect().into_element(),
    };
    let clear = if search.is_empty() {
        rect().into_element()
    } else {
        let mut query = query;
        Button::new()
            .compact()
            .flat()
            .child("Clear")
            .on_press(move |_| query.set(String::new()))
            .into_element()
    };

    rect()
        .expanded()
        .background((255, 255, 255))
        .padding((12., 16.))
        .spacing(10.)
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Input::new(query)
                        .placeholder("Search icons")
                        .width(Size::px(420.)),
                )
                .child(clear)
                .child(
                    label()
                        .font_size(12.)
                        .color((120, 120, 130))
                        .text(format!("{count} icons")),
                )
                .child(
                    label()
                        .font_size(12.)
                        .color((60, 150, 90))
                        .text(copied_text),
                ),
        )
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .spacing(8.)
                .cross_align(Alignment::Center)
                .child(swatches)
                .child(style_tabs)
                .child(variant_tabs)
                .child(tab(
                    "Select",
                    current_selected,
                    current_style == Style::Layered,
                    selected,
                    true,
                ))
                .child(
                    Select::new()
                        .selected_item(format!("{current_size} px"))
                        .children([16usize, 24, 32, 48].into_iter().map(|value| {
                            let mut size = size;
                            MenuItem::new()
                                .selected(current_size == value)
                                .on_press(move |_| size.set(value))
                                .child(format!("{value} px"))
                        })),
                ),
        )
        .child(
            rect().width(Size::fill()).height(Size::fill()).child(
                VirtualScrollView::new_with_data_controlled(
                    data,
                    move |item, data: &ViewData| icon_row(item, data, copied),
                    scroll_controller,
                )
                .length(rows)
                .item_size(ROW_HEIGHT),
            ),
        )
}

fn segment(children: Vec<Element>) -> Element {
    rect()
        .horizontal()
        .padding(3.)
        .spacing(2.)
        .corner_radius(10.)
        .background((238, 238, 242))
        .children(children)
        .into_element()
}

fn tab<T: Clone + PartialEq + 'static>(
    text: &'static str,
    active: bool,
    enabled: bool,
    mut state: State<T>,
    value: T,
) -> Element {
    let button = Button::new().compact().flat().child(text);
    let button = if active { button.filled() } else { button };
    button
        .enabled(enabled)
        .on_press(move |_| state.set(value.clone()))
        .into_element()
}

fn swatch(color: Color, active: bool, mut selected: State<Color>) -> Element {
    let circle = rect()
        .width(Size::px(26.))
        .height(Size::px(26.))
        .center()
        .corner_radius(13.);
    let circle = if active {
        circle.border(Border::new().width(2.).fill(Color::from_rgb(160, 160, 170)))
    } else {
        circle
    };
    circle
        .on_press(move |_| selected.set(color))
        .child(
            rect()
                .width(Size::px(16.))
                .height(Size::px(16.))
                .corner_radius(8.)
                .background(color),
        )
        .into_element()
}

fn icon_row(item: VirtualItem, data: &ViewData, copied: State<String>) -> Element {
    let start = item.index * COLUMNS;
    let end = (start + COLUMNS).min(data.icons.len());
    rect()
        .key(item.index)
        .horizontal()
        .width(Size::fill())
        .height(Size::px(item.size))
        .children((start..end).map(|index| icon_card(data.icons[index], data, copied)))
        .into_element()
}

fn icon_card(source: IconSource, data: &ViewData, mut copied: State<String>) -> Element {
    let icon = match source {
        IconSource::Layered(_, make) => KubaiIcon::layered(make()),
        IconSource::Duotone(_, make) => KubaiIcon::duotone(make()),
        IconSource::Line(_, make) => KubaiIcon::line(make()),
    }
    .color(data.color)
    .size(data.size)
    .variant(data.variant)
    .selected(data.selected)
    .animated(true)
    .async_rasterization(true);
    let name = source.name();
    let pretty = pretty_name(name);
    let code = source.code();

    rect()
        .width(Size::percent(12.5))
        .height(Size::fill())
        .padding(4.)
        .child(
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .corner_radius(12.)
                .background((247, 247, 249))
                .on_press(move |_| {
                    copied.set(format!("Copied: {code}"));
                    let write = Clipboard::set_text(code.clone());
                    spawn(async move {
                        let _ = write.await;
                    });
                })
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .center()
                        .padding((0., 0., 18., 0.))
                        .child(icon),
                )
                .child(
                    label()
                        .position(Position::new_absolute().left(0.).bottom(8.))
                        .width(Size::percent(100.))
                        .text_align(TextAlign::Center)
                        .font_size(12.)
                        .color((80, 80, 92))
                        .max_lines(1)
                        .text_overflow(TextOverflow::Ellipsis)
                        .text(pretty),
                ),
        )
        .into_element()
}
