#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
use freya::prelude::*;
use kubai_icons_freya::{
    KubaiIcon, KubaiIconsConfig, duotone, layered, line, use_init_kubai_icons,
};

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    use_init_kubai_icons(KubaiIconsConfig::new().size(80.).animated(true));

    rect()
        .horizontal()
        .main_align(Alignment::SpaceEvenly)
        .cross_align(Alignment::Center)
        .expanded()
        .child(
            KubaiIcon::layered(layered::folder())
                .color((120, 50, 255))
                .animated(false),
        )
        .child(KubaiIcon::layered(layered::folder_plus()))
        .child(KubaiIcon::duotone(duotone::camera()).color((120, 50, 255)))
        .child(KubaiIcon::line(line::lock()))
        .child(
            KubaiIcon::line(line::lock())
                .variant(line::Variant::Fill)
                .stroke_width(3.),
        )
        .child(
            KubaiIcon::layered(layered::bookmark())
                .variant(layered::Variant::Soft)
                .selected(true),
        )
}
