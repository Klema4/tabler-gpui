# tabler-gpui

[Tabler Icons](https://tabler.io/icons) for [GPUI](https://gpui.rs): a generated `IconName` enum, virtual SVG asset paths, [`TablerAssetSource`](src/asset.rs), and an [`Icon`](src/icon.rs) element.

## Sync icons

Tabler SVGs are not committed (6000+ files). Pull them from npm:

```bash
python3 scripts/sync_tabler.py
```

This reads `@tabler/icons` (installing it locally via `npm` when needed) and writes kebab-case files under `assets/svgs/`.

## Naming

| Tabler pack | Rust variant |
|-------------|--------------|
| `outline/home.svg` | `IconName::Home` |
| `filled/home.svg` | `IconName::HomeFilled` |

File names are kebab-case derived from the variant (`HomeFilled` → `home-filled.svg`).

## Usage

Register the asset source when starting your app:

```rust
use gpui_platform::application;
use tabler_gpui::TablerAssetSource;

application()
    .with_assets(TablerAssetSource)
    .run(|_cx| {
        // ...
    });
```

Render icons in your UI:

```rust
use tabler_gpui::{Icon, IconName};

div().child(Icon::new(IconName::Home).size_px(20.0));
// or: div().child(Icon::from(IconName::Settings));
```

For release builds, copy only the SVGs you need next to the binary:

```text
assets/tabler-icons/<file>.svg
```

Or set `TABLER_ICON_ASSETS_DIR` to a directory containing those files.

During `cargo run`, icons resolve from this crate's `assets/svgs/` via a dev fallback on the virtual path.

## License

MIT. Tabler Icons are MIT — see [Tabler license](https://github.com/tabler/tabler-icons/blob/main/LICENSE).