use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const ICON_SET: &str = "tabler";

fn main() {
    if let Err(error) = try_main() {
        eprintln!("cargo:error=failed to generate {ICON_SET} icon bindings: {error}");
        std::process::exit(1);
    }
}

fn try_main() -> io::Result<()> {
    let out_dir = env::var_os("OUT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set"))?;
    let svg_dir = Path::new("assets/svgs");

    if !svg_dir.is_dir() || fs::read_dir(svg_dir).map_or(true, |mut d| d.next().is_none()) {
        println!(
            "cargo:warning=No Tabler SVGs in assets/svgs/. Run: python3 scripts/sync_tabler.py"
        );
    }

    let mut entries = Vec::new();
    if svg_dir.is_dir() {
        for entry in fs::read_dir(svg_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "svg") {
                let stem = path_component_to_str(path.file_stem(), &path, "file stem")?;
                let file_name = path_component_to_str(path.file_name(), &path, "file name")?;
                entries.push((to_pascal_case(stem), file_name.to_string()));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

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

    println!("cargo:rerun-if-changed=assets/svgs/");
    Ok(())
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