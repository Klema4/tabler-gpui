# tabler-gpui

[Tabler Icons](https://tabler.io/icons) for [GPUI](https://gpui.rs): a generated `IconName` enum, virtual SVG asset paths, [`TablerAssetSource`](src/asset.rs), and an [`Icon`](src/icon.rs) element.

Icons ship as a bundled tarball inside the crate — `cargo add tabler-gpui` is enough; no npm or sync step for app authors.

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

### Shipped app binaries

For a release binary copied without the Cargo registry tree, bundle the SVGs you need:

```text
assets/tabler-icons/<file>.svg
```

Or set `TABLER_ICON_ASSETS_DIR` to that directory.

## Maintainers: bump Tabler version

```bash
python3 scripts/sync_tabler.py
```

This refreshes `assets/tabler-icons-<version>.tar.gz`, `assets/tabler-icons.version`, and `assets/TABLER_ICONS_LICENSE`, plus gitignored loose files under `assets/svgs/` for inspection.

## License

MIT — Copyright (c) 2026 Adam Klement.

Bundled SVG icons are [Tabler Icons](https://github.com/tabler/tabler-icons) (MIT). See [`assets/TABLER_ICONS_LICENSE`](assets/TABLER_ICONS_LICENSE).