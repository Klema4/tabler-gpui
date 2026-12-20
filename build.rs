use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use tar::Archive;

fn main() {
    if let Err(error) = try_main() {
        eprintln!("cargo:error=failed to generate tabler icon bindings: {error}");
        std::process::exit(1);
    }
}

fn try_main() -> io::Result<()> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        io::Error::new(io::ErrorKind::NotFound, "CARGO_MANIFEST_DIR is not set")
    })?);
    let out_dir = env::var_os("OUT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set"))?;

    let svg_root = resolve_svg_root(&manifest_dir, &out_dir)?;
    println!(
        "cargo:rustc-env=TABLER_ICON_SVG_ROOT={}",
        svg_root.display()
    );

    let mut entries = Vec::new();
    for entry in fs::read_dir(&svg_root)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "svg") {
            let stem = path_component_to_str(path.file_stem(), &path, "file stem")?;
            let file_name = path_component_to_str(path.file_name(), &path, "file name")?;
            entries.push((to_pascal_case(stem), file_name.to_string()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    if entries.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no Tabler SVGs found; maintainer should run scripts/sync_tabler.py",
        ));
    }

    let generated = out_dir.join("generated.rs");
    let mut f = fs::File::create(&generated)?;
    writeln!(f, "// Auto-generated — {} icons", entries.len())?;
    writeln!(f, "/// Strongly typed Tabler icon asset names.")?;
    writeln!(f, "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]")?;
    writeln!(f, "pub enum IconName {{")?;
    for (variant, file) in &entries {
        let kebab = file.strip_suffix(".svg").unwrap_or(file);
        writeln!(f, "    /// Tabler icon `{}`.", kebab)?;
        writeln!(f, "    {},", variant)?;
    }
    writeln!(f, "}}")?;
    writeln!(f)?;
    writeln!(f, "impl IconName {{")?;
    writeln!(f, "    /// Every icon in stable name order.")?;
    writeln!(f, "    pub const fn all() -> &'static [IconName] {{")?;
    writeln!(f, "        &[")?;
    for (variant, _) in &entries {
        writeln!(f, "            IconName::{},", variant)?;
    }
    writeln!(f, "        ]")?;
    writeln!(f, "    }}")?;
    writeln!(
        f,
        "    /// Bundled SVG file name (kebab-case, includes `.svg`)."
    )?;
    writeln!(f, "    pub fn file(&self) -> &'static str {{")?;
    writeln!(f, "        match self {{")?;
    for (variant, file) in &entries {
        writeln!(f, "            IconName::{} => {:?},", variant, file)?;
    }
    writeln!(f, "        }}")?;
    writeln!(f, "    }}")?;
    writeln!(f, "}}")?;

    let version_file = manifest_dir.join("assets/tabler-icons.version");
    if version_file.is_file() {
        println!("cargo:rerun-if-changed={}", version_file.display());
    }
    if let Ok(version) = fs::read_to_string(&version_file) {
        let version = version.trim();
        let archive = manifest_dir.join(format!("assets/tabler-icons-{version}.tar.gz"));
        if archive.is_file() {
            println!("cargo:rerun-if-changed={}", archive.display());
        }
    }
    println!("cargo:rerun-if-changed=assets/svgs/");
    Ok(())
}

fn resolve_svg_root(manifest_dir: &Path, out_dir: &Path) -> io::Result<PathBuf> {
    let loose = manifest_dir.join("assets/svgs");
    if dir_has_svgs(&loose) {
        return Ok(loose);
    }

    let version_path = manifest_dir.join("assets/tabler-icons.version");
    let version = fs::read_to_string(&version_path)
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "missing assets/tabler-icons.version; run scripts/sync_tabler.py",
            )
        })?
        .trim()
        .to_string();

    let archive = manifest_dir.join(format!("assets/tabler-icons-{version}.tar.gz"));
    if !archive.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("missing bundled archive {}", archive.display()),
        ));
    }

    let extract_root = out_dir.join("tabler-svgs");
    let stamp = extract_root.join(".extracted");
    let needs_extract = !stamp.is_file()
        || fs::read_to_string(&stamp).unwrap_or_default().trim() != version;

    if needs_extract {
        if extract_root.exists() {
            fs::remove_dir_all(&extract_root)?;
        }
        fs::create_dir_all(&extract_root)?;
        extract_tar_gz(&archive, &extract_root)?;
        fs::write(&stamp, format!("{version}\n"))?;
    }

    if !dir_has_svgs(&extract_root) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("archive {} contained no SVG files", archive.display()),
        ));
    }

    Ok(extract_root)
}

fn extract_tar_gz(archive_path: &Path, dest: &Path) -> io::Result<()> {
    let file = fs::File::open(archive_path)?;
    let decoder = GzDecoder::new(file);
    let mut archive = Archive::new(decoder);
    archive.unpack(dest)?;
    Ok(())
}

fn dir_has_svgs(dir: &Path) -> bool {
    dir.is_dir()
        && fs::read_dir(dir).map_or(false, |mut entries| {
            entries.any(|entry| {
                entry
                    .ok()
                    .map(|e| e.path().extension().is_some_and(|ext| ext == "svg"))
                    .unwrap_or(false)
            })
        })
}

fn path_component_to_str<'a>(
    component: Option<&'a std::ffi::OsStr>,
    path: &Path,
    label: &str,
) -> io::Result<&'a str> {
    component
        .and_then(|c| c.to_str())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("icon SVG {} is not valid UTF-8: {}", label, path.display()),
            )
        })
}

fn to_pascal_case(value: &str) -> String {
    let mut out = String::new();
    for part in value.split(|ch: char| !ch.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        out.push_str("Icon");
    }
    if out.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        out.insert(0, 'I');
    }
    out
}