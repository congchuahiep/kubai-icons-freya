<p align="center">
  <img src="https://raw.githubusercontent.com/kubai087/kubai-icons/refs/heads/master/site/src/app/icon.svg" width="72" height="72" alt="" />
</p>

<h1 align="center">kubai-icons-freya</h1>

<p align="center">
  <a href="https://github.com/congchuahiep/kubai-icons-freya/actions/workflows/ci.yml"><img src="https://github.com/congchuahiep/kubai-icons-freya/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://crates.io/crates/kubai-icons-freya"><img src="https://img.shields.io/crates/v/kubai-icons-freya.svg" alt="crates.io" /></a>
  <a href="https://docs.rs/kubai-icons-freya"><img src="https://img.shields.io/docsrs/kubai-icons-freya" alt="docs.rs" /></a>
</p>

<p align="center">
  <strong>More than 5,600 <a href="https://icons.kubai.design/">Kubai Icons</a> in three styles for <a href="https://freyaui.dev">Freya</a>, with their hover motion.</strong>
</p>

Every icon of the `layered`, `duotone` and `line` styles is available through
`KubaiIcon`, which draws the icon with `SvgViewer` and optionally plays its
hover motion. The defaults of every icon are set with `use_init_kubai_icons`.

## Usage

```shell
cargo add kubai-icons-freya freya
```

```toml
[dependencies]
freya = "0.6.0-alpha.6"
kubai-icons-freya = "0.1.1"
```

```rust
use freya::prelude::*;
use kubai_icons_freya::{
    KubaiIcon,
    layered,
};

fn app() -> impl IntoElement {
    KubaiIcon::layered(layered::folder())
        .color((120, 50, 255))
        .size(32.)
}
```

The three styles have their own constructors:

```rust
KubaiIcon::layered(layered::folder_plus())
KubaiIcon::duotone(duotone::camera())
KubaiIcon::line(line::lock())
```

The `duotone` and `line` functions return references to static icons. The `ALL`
of each module lists every icon by name, for icon pickers.

## Defaults

Icons without an explicit option use black, 24px and no motion. Change the
defaults for the whole app with `use_init_kubai_icons` in the root component:

```rust
use freya::prelude::*;
use kubai_icons_freya::{
    KubaiIcon,
    KubaiIconsConfig,
    layered,
    use_init_kubai_icons,
};

fn app() -> impl IntoElement {
    use_init_kubai_icons(
        KubaiIconsConfig::new()
            .color((40, 40, 40))
            .size(28.)
            .animated(true),
    );

    KubaiIcon::layered(layered::folder())
}
```

It returns the `State<KubaiIconsConfig>` so the defaults can be changed later.
Per-icon `.color()`, `.size()` and `.animated()` override the defaults.

## Options

| Method                              | Description                                                                                   |
| ----------------------------------- | --------------------------------------------------------------------------------------------- |
| `.color(impl Into<Color>)`          | The icon color. Defaults to the configured color, black otherwise.                            |
| `.size(f32)`                        | The width and height of the icon in pixels. Defaults to the configured size, `24.` otherwise. |
| `.animated(bool)`                   | Plays the hover motion of the icon. Defaults to the configured value, `false` otherwise.      |
| `.variant(impl Into<KubaiVariant>)` | How a `layered` or `line` icon is drawn. Accepts `layered::Variant` and `line::Variant`.      |
| `.stroke_width(f32)`                | The stroke width of a `line` icon. Defaults to `2.0`.                                         |
| `.selected(bool)`                   | The on state of a `layered` icon that supports it, such as a bookmark.                        |
| `.badge(impl Into<Color>)`          | The color of the corner badge, such as a plus. Defaults to the icon tone.                     |
| `.async_rasterization(bool)`        | Rasterizes the icon SVG in the background. Defaults to `false`.                               |

`KubaiIcon` also implements `LayoutExt`, so builders like `.width(Size)`,
`.height(Size)` and `.margin(...)` work as on other Freya components. Sizes not
set by layout builders fall back to the configured size.

The hover motion of `layered` icons rasterizes an SVG with a blur filter every
frame, so it costs more than `duotone` and `line`. When Freya turns animations
off, icons snap to their pose instead of playing frames.

## Demos

```shell
cargo run --example demo
```

Hover the last three icons to see their motion.

```shell
cargo run --example browser
```

An icon browser for every icon of the three styles, with search, color, style,
variant, selected state and size controls. Click a card to copy its code, such
as `layered::folder()`.

<p align="center">
  <img src="https://raw.githubusercontent.com/congchuahiep/kubai-icons-freya/main/public/browser-example.png" alt="The icon browser showing a grid of Kubai icons with search, color, style, variant, selected state and size controls" width="800" />
</p>

## Tests

```shell
cargo test
```

## License

MIT. Icons come from [Kubai Icons](https://icons.kubai.design/), MIT licensed.
The Kubai name and logo belong to Kubai Icons.
