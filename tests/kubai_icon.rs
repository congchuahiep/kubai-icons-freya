use std::time::Duration;

use freya::{
    elements::image::{ImageElement, ImageHandle},
    prelude::*,
};
use freya_testing::prelude::*;
use kubai_icons_freya::{
    KubaiAnimation, KubaiIcon, KubaiIconsConfig, duotone, layered, line, use_init_kubai_icons,
};

fn handles(test: &TestingRunner) -> Vec<ImageHandle> {
    test.query(&find::element_type::<ImageElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ImageElement>())
        .map(|element| element.image_handle.clone())
        .collect()
}

fn hoverable(icon: KubaiIcon, animation: KubaiAnimation, speed: f32) -> impl IntoElement {
    let mut hovered = use_state(|| false);

    rect().expanded().center().child(
        rect()
            .width(Size::px(200.))
            .height(Size::px(100.))
            .center()
            .on_pointer_enter(move |_| hovered.set(true))
            .on_pointer_leave(move |_| hovered.set(false))
            .child(
                icon.animated(true)
                    .animation_speed(speed)
                    .animate_when(*hovered.read(), animation),
            ),
    )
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

#[test]
fn variants_draw_different_images() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(KubaiIcon::line(line::lock()).size(32.))
            .child(
                KubaiIcon::line(line::lock())
                    .size(32.)
                    .variant(line::Variant::Fill),
            )
            .child(KubaiIcon::layered(layered::folder()).size(32.))
            .child(
                KubaiIcon::layered(layered::folder())
                    .size(32.)
                    .variant(layered::Variant::Soft),
            )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 4);
    assert!(
        handles[0] != handles[1],
        "a different line variant should draw a different image"
    );
    assert!(
        handles[2] != handles[3],
        "a different layered variant should draw a different image"
    );
}

#[test]
fn stroke_width_draws_different_images() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(KubaiIcon::line(line::lock()).size(32.))
            .child(KubaiIcon::line(line::lock()).size(32.).stroke_width(4.))
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 2);
    assert!(
        handles[0] != handles[1],
        "a different stroke width should draw a different image"
    );
}

#[test]
fn badge_color_draws_different_images() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(KubaiIcon::layered(layered::folder_plus()).size(32.))
            .child(
                KubaiIcon::layered(layered::folder_plus())
                    .size(32.)
                    .badge((255, 0, 0)),
            )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 2);
    assert!(
        handles[0] != handles[1],
        "a different badge color should draw a different image"
    );
}

#[test]
fn selected_changes_layered_icon() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(KubaiIcon::layered(layered::bookmark()).size(32.))
            .child(
                KubaiIcon::layered(layered::bookmark())
                    .size(32.)
                    .selected(true),
            )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 2);
    assert!(
        handles[0] != handles[1],
        "a selected icon should draw a different image"
    );
}

#[test]
fn layout_sets_icon_box() {
    fn app() -> impl IntoElement {
        rect()
            .horizontal()
            .expanded()
            .child(
                KubaiIcon::line(line::lock())
                    .width(Size::px(40.))
                    .height(Size::px(30.))
                    .margin((0., 0., 0., 8.)),
            )
            .child(KubaiIcon::line(line::lock()).size(20.))
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 2);
    let first = handles[0].image.dimensions();
    let second = handles[1].image.dimensions();
    assert_eq!((first.width, first.height), (40, 30));
    assert_eq!((second.width, second.height), (20, 20));
}

#[test]
fn async_icon_rasterizes() {
    fn app() -> impl IntoElement {
        rect().expanded().center().child(
            KubaiIcon::layered(layered::folder())
                .size(32.)
                .async_rasterization(true),
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    test.poll(Duration::from_millis(1), Duration::from_millis(120));
    test.sync_and_update();

    let handles = handles(&test);
    assert_eq!(handles.len(), 1);
    let dimensions = handles[0].image.dimensions();
    assert_eq!((dimensions.width, dimensions.height), (32, 32));
}

#[test]
fn svg_viewer_inherits_config_and_stays_static() {
    fn app() -> impl IntoElement {
        use_init_kubai_icons(KubaiIconsConfig::new().size(48.).animated(true));

        rect()
            .expanded()
            .center()
            .child(SvgViewer::from(KubaiIcon::layered(layered::folder())))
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

    let hovered = handles(&test);
    assert_eq!(hovered.len(), 1);
    assert!(
        hovered[0] == rest[0],
        "the converted SvgViewer should not animate"
    );
}

#[test]
fn svg_viewer_conversion_works_outside_freya() {
    let mut default_viewer = KubaiIcon::layered(layered::folder()).into_svg_viewer();
    let mut configured = KubaiIcon::line(line::lock())
        .into_svg_viewer_with_config(&KubaiIconsConfig::new().size(40.));
    let mut from_icon = SvgViewer::from(KubaiIcon::duotone(duotone::camera()));

    assert_eq!(default_viewer.layout_mut().width, Size::px(24.));
    assert_eq!(configured.layout_mut().width, Size::px(40.));
    assert_eq!(from_icon.layout_mut().height, Size::px(24.));
}

#[test]
fn animate_when_loop_follows_parent_hover() {
    fn app() -> impl IntoElement {
        hoverable(
            KubaiIcon::layered(layered::folder()),
            KubaiAnimation::Loop,
            1.,
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    let started = handles(&test);
    assert!(
        started[0] != rest[0],
        "hovering the parent should start the motion"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1100));
    test.sync_and_update();
    let looping = handles(&test);
    assert!(
        looping[0] != started[0],
        "loop should keep animating while hovered"
    );

    test.move_cursor_to((10., 10.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    let leaving = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    let finishing = handles(&test);
    assert!(
        finishing[0] != leaving[0],
        "the current cycle should finish after leaving"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1200));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(200));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "loop should stop after the current cycle"
    );
}

#[test]
fn animate_when_once_replays_on_each_true() {
    fn app() -> impl IntoElement {
        hoverable(
            KubaiIcon::duotone(duotone::camera()),
            KubaiAnimation::Once,
            1.,
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    let started = handles(&test);
    assert!(started[0] != rest[0], "true should play one cycle");

    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != started[0],
        "once should keep animating during its cycle"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1600));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(150));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "once should stop after one cycle"
    );

    test.move_cursor_to((10., 10.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    let after_leave = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(150));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == after_leave[0],
        "false should do nothing after a cycle"
    );

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != after_leave[0],
        "a new true should replay"
    );
}

#[test]
fn animate_when_line_loops_and_finishes_cycle() {
    fn app() -> impl IntoElement {
        hoverable(KubaiIcon::line(line::lock()), KubaiAnimation::Loop, 1.)
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != rest[0],
        "hovering the parent should start the line motion"
    );

    test.move_cursor_to((10., 10.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    let leaving = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != leaving[0],
        "the line cycle should finish after leaving"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1200));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(200));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "line loop should stop after the current cycle"
    );
}

#[test]
fn animate_when_once_finishes_cycle_and_queues_one_more() {
    fn app() -> impl IntoElement {
        hoverable(
            KubaiIcon::layered(layered::folder()),
            KubaiAnimation::Once,
            1.,
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.move_cursor_to((10., 10.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));

    test.poll(Duration::from_millis(4), Duration::from_millis(900));
    test.sync_and_update();
    let queued = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != queued[0],
        "a queued once cycle should play after the current one"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1000));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(200));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "queued once should stop after one more cycle"
    );
}

#[test]
fn animate_when_line_native_loop_follows_trigger() {
    fn app() -> impl IntoElement {
        hoverable(
            KubaiIcon::line(line::airplay_audio()),
            KubaiAnimation::Loop,
            1.,
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);
    assert_eq!(rest.len(), 1);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    let started = handles(&test);
    assert!(
        started[0] != rest[0],
        "hovering the parent should start the native line loop"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1000));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != started[0],
        "native line loop should keep animating while hovered"
    );

    test.move_cursor_to((10., 10.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    let leaving = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(120));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != leaving[0],
        "native line loop should finish the current cycle"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(1000));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(200));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "native line loop should stop after the current cycle"
    );
}

#[test]
fn animate_when_once_respects_animation_speed() {
    fn app() -> impl IntoElement {
        hoverable(
            KubaiIcon::layered(layered::folder()),
            KubaiAnimation::Once,
            4.,
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    let moving = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(80));
    test.sync_and_update();
    assert!(
        handles(&test)[0] != moving[0],
        "speed 4 should move the icon quickly"
    );

    test.poll(Duration::from_millis(4), Duration::from_millis(500));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(150));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "speed 4 once should finish sooner than the normal cycle"
    );
}

#[test]
fn hover_motion_respects_animation_speed() {
    fn app() -> impl IntoElement {
        rect().expanded().center().child(
            KubaiIcon::layered(layered::folder())
                .size(64.)
                .animated(true)
                .animation_speed(4.),
        )
    }

    let mut test = launch_test(app);
    test.sync_and_update();
    let rest = handles(&test);

    test.move_cursor_to((250., 250.));
    test.poll(Duration::from_millis(4), Duration::from_millis(50));
    test.sync_and_update();
    let started = handles(&test);
    assert!(started[0] != rest[0], "hovering should start the motion");

    test.poll(Duration::from_millis(4), Duration::from_millis(300));
    test.sync_and_update();
    let stopped = handles(&test);
    test.poll(Duration::from_millis(4), Duration::from_millis(150));
    test.sync_and_update();
    assert!(
        handles(&test)[0] == stopped[0],
        "speed 4 should finish the hover transition quickly"
    );
}
