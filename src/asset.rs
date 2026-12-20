use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Virtual asset prefix for Tabler SVG paths passed to [`gpui::svg`].
pub const TABLER_ICON_PREFIX: &str = "tabler-icon://";

const SET: &str = "tabler";

const FALLBACK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" data-tabler-icon-fallback="true" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="4"/><path d="M9.5 9a2.5 2.5 0 0 1 4.25-1.77 2.5 2.5 0 0 1-.35 3.84c-.86.58-1.4 1.02-1.4 2.18"/><path d="M12 17h.01"/></svg>"##;

/// Builds a virtual SVG path for a bundled Tabler icon.
///
/// The optional `dev_path` suffix lets `cargo run` resolve icons from the crate
/// tree before you copy SVGs next to the binary (`assets/tabler-icons/`).
pub fn icon_asset_path(file: &'static str, dev_path: Option<String>) -> Cow<'static, str> {
    match dev_path {
        Some(dev) => Cow::Owned(format!("{TABLER_ICON_PREFIX}{SET}/{file}?dev={dev}")),
        None => Cow::Owned(format!("{TABLER_ICON_PREFIX}{SET}/{file}")),
    }
}

#[derive(Debug, Clone)]
struct IconRequest {
    file: String,
    dev_path: Option<PathBuf>,
}

impl IconRequest {
    fn parse(path: &str) -> Option<Self> {
        let rest = path.strip_prefix(TABLER_ICON_PREFIX)?;
        let (resource, query) = rest.split_once('?').unwrap_or((rest, ""));
        let (set, file) = resource.split_once('/')?;
        if set != SET || file.is_empty() || file.contains("..") {
            return None;
        }
        let dev_path = query
            .strip_prefix("dev=")
            .filter(|v| !v.is_empty())
            .map(|v| PathBuf::from(v.strip_prefix("file://").unwrap_or(v)));
        Some(Self {
            file: file.to_string(),
            dev_path,
        })
    }

    fn candidates(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Ok(dir) = env::var("TABLER_ICON_ASSETS_DIR") {
            out.push(PathBuf::from(dir).join(&self.file));
        }
        if let Ok(exe) = env::current_exe() {
            if let Some(dir) = exe.parent() {
                out.push(dir.join("assets/tabler-icons").join(&self.file));
                out.push(dir.join("../assets/tabler-icons").join(&self.file));
                out.push(
                    dir.join("../Resources/assets/tabler-icons")
                        .join(&self.file),
                );
            }
        }
        if let Ok(cwd) = env::current_dir() {
            out.push(cwd.join("assets/tabler-icons").join(&self.file));
        }
        if let Some(dev) = &self.dev_path {
            out.push(dev.clone());
        }
        out
    }
}

/// GPUI [`AssetSource`] that resolves Tabler virtual paths to SVG bytes.
#[derive(Debug, Default, Clone, Copy)]
pub struct TablerAssetSource;

impl AssetSource for TablerAssetSource {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(request) = IconRequest::parse(path) {
            return load_virtual(&request);
        }

        let path = path.strip_prefix("file://").unwrap_or(path);
        if path.is_empty() {
            return Ok(None);
        }
        match fs::read(path) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn load_virtual(request: &IconRequest) -> Result<Option<Cow<'static, [u8]>>> {
    for candidate in request.candidates() {
        match fs::read(&candidate) {
            Ok(bytes) => return Ok(Some(Cow::Owned(bytes))),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(Some(Cow::Borrowed(FALLBACK_SVG.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AssetSource;
    use std::path::Path;

    #[test]
    fn loads_svg_via_dev_path_suffix() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let svg_dir = manifest.join("assets/svgs");
        if !svg_dir.is_dir() {
            return;
        }
        let file = fs::read_dir(&svg_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.path().extension().is_some_and(|x| x == "svg"));
        let Some(entry) = file else {
            return;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let dev = entry.path();
        let path = icon_asset_path(
            Box::leak(name.clone().into_boxed_str()),
            Some(dev.to_string_lossy().into_owned()),
        );
        let bytes = TablerAssetSource
            .load(&path)
            .unwrap()
            .expect("svg should load");
        assert!(std::str::from_utf8(&bytes).unwrap().contains("<svg"));
    }
}