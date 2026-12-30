use std::time::Duration;

use freya::{
    elements::image::{ImageElement, ImageHandle},
    prelude::*,
};
use freya_testing::prelude::*;
use kubai_icons_freya::{
    KubaiIcon, KubaiIconsConfig, duotone, layered, line, use_init_kubai_icons,
};

fn handles(test: &TestingRunner) -> Vec<ImageHandle> {
    test.query(&find::element_type::<ImageElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ImageElement>())
        .map(|element| element.image_handle.clone())
        .collect()
}

#[test]
fn renders_every_style() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(KubaiIcon::layered(layered::folder()).size(32.))
            .child(KubaiIcon::duotone(duotone::camera()).size(40.))
            .child(KubaiIcon::line(line::lock()).size(48.))
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 3, "each icon should rasterize to an image");
    let sizes: Vec<(i32, i32)> = handles
        .iter()
        .map(|handle| {
            let dimensions = handle.image.dimensions();
            (dimensions.width, dimensions.height)
        })
        .collect();
    assert_eq!(sizes, vec![(32, 32), (40, 40), (48, 48)]);
}

#[test]
fn static_icon_ignores_hover() {
    fn app() -> impl IntoElement {
        rect()
            .expanded()
            .center()
            .child(KubaiIcon::layered(layered::folder()).size(64.))
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();

    let hovered = handles(&test);
    assert_eq!(hovered.len(), 1);
    assert!(
        hovered[0] == rest[0],
        "a static icon should not animate on hover"
    );
}

#[test]
fn animated_icon_draws_frames_on_hover() {
    fn app() -> impl IntoElement {
        rect().expanded().center().child(
            KubaiIcon::layered(layered::folder())
                .size(64.)
                .animated(true),
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();

    let moving = handles(&test);
    assert_eq!(moving.len(), 1);
    assert!(
        moving[0] != rest[0],
        "a hovered animated icon should draw newer frames"
    );
}

#[test]
fn config_sets_defaults() {
    fn app() -> impl IntoElement {
        use_init_kubai_icons(KubaiIconsConfig::new().size(48.).animated(true));

        rect()
            .expanded()
            .center()
            .child(KubaiIcon::layered(layered::folder()))
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);
    let dimensions = rest[0].image.dimensions();
    assert_eq!((dimensions.width, dimensions.height), (48, 48));

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();

    let moving = handles(&test);
    assert_eq!(moving.len(), 1);
    assert!(
        moving[0] != rest[0],
        "the configured motion should play on hover"
    );
}

#[test]
fn instance_overrides_config() {
    fn app() -> impl IntoElement {
        use_init_kubai_icons(KubaiIconsConfig::new().size(40.).animated(true));

        rect().expanded().center().child(
            KubaiIcon::layered(layered::folder())
                .size(16.)
                .animated(false),
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);
    let dimensions = rest[0].image.dimensions();
    assert_eq!((dimensions.width, dimensions.height), (16, 16));

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();

    let hovered = handles(&test);
    assert_eq!(hovered.len(), 1);
    assert!(
        hovered[0] == rest[0],
        "the instance motion override should keep the icon still"
    );
}
