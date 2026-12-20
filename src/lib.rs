//! Tabler Icons for [GPUI](https://gpui.rs).
//!
//! # Setup
//!
//! 1. Sync SVGs: `python3 scripts/sync_tabler.py`
//! 2. Register the asset source when starting your app:
//!
//! ```ignore
//! use gpui_platform::application;
//! use tabler_gpui::TablerAssetSource;
//!
//! application()
//!     .with_assets(TablerAssetSource)
//!     .run(|_cx| {
//!         // open a window and use `tabler_gpui::Icon` / `IconName`
//!     });
//! ```
//!
//! # Usage
//!
//! ```no_run
//! use tabler_gpui::{Icon, IconName};
//!
//! let _home = Icon::new(IconName::Home).size_px(20.0);
//! ```

mod asset;
mod icon;

pub use asset::{TablerAssetSource, TABLER_ICON_PREFIX, icon_asset_path};
pub use icon::Icon;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

use std::borrow::Cow;

/// Maps an icon identifier to the GPUI SVG asset path.
pub trait IntoIconPath {
    fn into_icon_path(&self) -> Cow<'static, str>;
}

impl IntoIconPath for IconName {
    fn into_icon_path(&self) -> Cow<'static, str> {
        Cow::Owned(self.asset_path())
    }
}

impl IntoIconPath for &str {
    fn into_icon_path(&self) -> Cow<'static, str> {
        Cow::Owned((*self).to_string())
    }
}

impl IconName {
    /// Virtual GPUI asset path for this icon (includes a dev fallback when built from source).
    pub fn asset_path(self) -> String {
        icon_asset_path(
            self.file(),
            Some(format!(
                "{}/assets/svgs/{}",
                env!("CARGO_MANIFEST_DIR"),
                self.file()
            )),
        )
        .into_owned()
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::new(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naming_matches_tabler_outline_home() {
        if IconName::all().is_empty() {
            return;
        }
        assert_eq!(IconName::Home.file(), "home.svg");
        assert!(IconName::Home.asset_path().starts_with(TABLER_ICON_PREFIX));
    }
}