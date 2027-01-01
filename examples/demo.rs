#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
use freya::prelude::*;
use kubai_icons_freya::{
    KubaiAnimation, KubaiIcon, KubaiIconsConfig, duotone, layered, line, use_init_kubai_icons,
};

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(600., 500.)))
}

fn app() -> impl IntoElement {
    use_init_kubai_icons(
        KubaiIconsConfig::new()
            .size(48.)
            .color((150, 120, 255))
            .animated(true),
    );

    rect()
        .expanded()
        .background((26, 26, 32))
        .color((240, 240, 245))
        .center()
        .spacing(14.)
        .child(
            label()
                .font_size(13.)
                .color((150, 150, 165))
                .text("Hover a row to drive its icon"),
        )
        .child(
            DemoItem::new(
                "Layered · Loop",
                "Loops at the original speed while the row is hovered",
                DemoIcon::LayeredFolder,
                KubaiAnimation::Loop,
                1.,
            )
            .key("layered-loop"),
        )
        .child(
            DemoItem::new(
                "Layered · Once · 2×",
                "Plays one full cycle per hover at twice the speed",
                DemoIcon::LayeredFolderPlus,
                KubaiAnimation::Once,
                2.,
            )
            .key("layered-once"),
        )
        .child(
            DemoItem::new(
                "Duotone · Loop · 0.5×",
                "Cycles the hover motion at half speed while hovered",
                DemoIcon::DuotoneCamera,
                KubaiAnimation::Loop,
                0.5,
            )
            .key("duotone-loop"),
        )
        .child(
            DemoItem::new(
                "Line · Once · 2×",
                "Finishes the cycle even when the pointer leaves early",
                DemoIcon::LineLock,
                KubaiAnimation::Once,
                2.,
            )
            .key("line-once"),
        )
}

#[derive(Clone, Copy, PartialEq)]
enum DemoIcon {
    LayeredFolder,
    LayeredFolderPlus,
    DuotoneCamera,
    LineLock,
}

impl DemoIcon {
    fn build(self) -> KubaiIcon {
        match self {
            Self::LayeredFolder => KubaiIcon::layered(layered::folder()),
            Self::LayeredFolderPlus => KubaiIcon::layered(layered::folder_plus()),
            Self::DuotoneCamera => KubaiIcon::duotone(duotone::camera()),
            Self::LineLock => KubaiIcon::line(line::lock()),
        }
    }
}

#[derive(PartialEq)]
struct DemoItem {
    key: DiffKey,
    title: &'static str,
    detail: &'static str,
    icon: DemoIcon,
    animation: KubaiAnimation,
    speed: f32,
}

impl DemoItem {
    fn new(
        title: &'static str,
        detail: &'static str,
        icon: DemoIcon,
        animation: KubaiAnimation,
        speed: f32,
    ) -> Self {
        Self {
            key: DiffKey::None,
            title,
            detail,
            icon,
            animation,
            speed,
        }
    }
}

impl KeyExt for DemoItem {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for DemoItem {
    fn render(&self) -> impl IntoElement {
        let mut hovered = use_state(|| false);
        let is_hovered = *hovered.read();

        rect()
            .width(Size::px(500.))
            .height(Size::px(84.))
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(16.)
            .padding((12., 18.))
            .corner_radius(12.)
            .background(if is_hovered {
                (52, 48, 74)
            } else {
                (38, 38, 48)
            })
            .on_pointer_enter(move |_| hovered.set(true))
            .on_pointer_leave(move |_| hovered.set(false))
            .child(
                self.icon
                    .build()
                    .size(56.)
                    .animated(true)
                    .animation_speed(self.speed)
                    .animate_when(is_hovered, self.animation),
            )
            .child(
                rect()
                    .spacing(4.)
                    .child(label().font_size(18.).text(self.title))
                    .child(
                        label()
                            .font_size(13.)
                            .color((170, 166, 190))
                            .text(self.detail),
                    ),
            )
    }
}
