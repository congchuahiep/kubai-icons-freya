# kubai-icons-freya

[Kubai Icons](https://icons.kubai.design/) for [Freya](https://freyaui.dev).

Every icon of the `layered`, `duotone` and `line` styles is available through
`KubaiIcon`, which draws the icon with `SvgViewer` and optionally plays its
hover motion.

## Usage

```toml
[dependencies]
freya = "0.6.0-alpha.6"
kubai-icons-freya = "0.1.0"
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

## Options

| Method | Description |
| --- | --- |
| `color(impl Into<Color>)` | The icon color. Defaults to the theme text color. |
| `size(f32)` | The width and height of the icon in pixels. Defaults to `24.`. |
| `animated(bool)` | Plays the hover motion of the icon. Defaults to `false`. |

The hover motion of `layered` icons rasterizes an SVG with a blur filter every
frame, so it costs more than `duotone` and `line`.

## Demo

```shell
cargo run --example demo
```

Hover the last three icons to see their motion.

## Tests

```shell
cargo test
```

## License

MIT. Icons come from [Kubai Icons](https://github.com/kubai087/kubai-icons),
MIT licensed.
