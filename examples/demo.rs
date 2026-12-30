#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
use freya::prelude::*;
use kubai_icons_freya::{KubaiIcon, duotone, layered, line};

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    rect()
        .horizontal()
        .main_align(Alignment::SpaceEvenly)
        .cross_align(Alignment::Center)
        .expanded()
        .child(
            KubaiIcon::layered(layered::folder())
                .color((120, 50, 255))
                .size(80.),
        )
        .child(
            KubaiIcon::layered(layered::folder_plus())
                .size(80.)
                .animated(true),
        )
        .child(
            KubaiIcon::duotone(duotone::camera())
                .color((120, 50, 255))
                .size(80.)
                .animated(true),
        )
        .child(KubaiIcon::line(line::lock()).size(80.).animated(true))
}
