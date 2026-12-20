use crate::IntoIconPath;
use gpui::{
    App, DefiniteLength, Hsla, IntoElement, Radians, RenderOnce, Transformation, Window,
    prelude::*, px,
};

/// GPUI SVG icon element for Tabler assets resolved through [`crate::TablerAssetSource`].
#[derive(IntoElement)]
pub struct Icon {
    asset_path: String,
    size: Option<DefiniteLength>,
    color: Option<Hsla>,
    rotation: Option<Radians>,
}

impl Icon {
    /// Renders the icon at `path`, usually from [`crate::IconName::asset_path`].
    pub fn new(path: impl IntoIconPath) -> Self {
        Self {
            asset_path: path.into_icon_path().into_owned(),
            size: None,
            color: None,
            rotation: None,
        }
    }

    pub fn size(mut self, size: impl Into<DefiniteLength>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn size_px(mut self, pixels: f32) -> Self {
        self.size = Some(px(pixels).into());
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn rotation(mut self, rotation: Radians) -> Self {
        self.rotation = Some(rotation);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or_else(|| px(24.0).into());
        let mut el = gpui::svg().path(self.asset_path).size(size);
        if let Some(color) = self.color {
            el = el.text_color(color);
        }
        if let Some(rotation) = self.rotation {
            el = el.with_transformation(Transformation::default().with_rotation(rotation));
        }
        el
    }
}