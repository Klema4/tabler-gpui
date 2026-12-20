#!/usr/bin/env python3
"""Refresh bundled Tabler icons: loose SVGs (gitignored), tarball, and license."""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "assets" / "svgs"
VERSION_FILE = ROOT / "assets" / "tabler-icons.version"
LICENSE_DEST = ROOT / "assets" / "TABLER_ICONS_LICENSE"


def pascal(value: str) -> str:
    out = "".join(
        (part[:1].upper() + part[1:]) for part in re.split(r"[^A-Za-z0-9]+", value) if part
    )
    if not out:
        out = "Icon"
    if out[0].isdigit():
        out = "I" + out
    return out


def kebab_from_variant(value: str) -> str:
    return re.sub(r"(?<!^)(?=[A-Z])", "-", value).lower() + ".svg"


def find_tabler_icons() -> Path:
    for base in (
        ROOT / "node_modules" / "@tabler" / "icons",
        ROOT.parent / "node_modules" / "@tabler" / "icons",
    ):
        if (base / "package.json").is_file():
            return base
    return ensure_npm_package()


def ensure_npm_package() -> Path:
    subprocess.run(
        ["npm", "install", "@tabler/icons@latest", "--no-save"],
        cwd=ROOT,
        check=True,
    )
    path = ROOT / "node_modules" / "@tabler" / "icons"
    if not (path / "package.json").is_file():
        sys.exit("npm install @tabler/icons failed")
    return path


def collect_entries(source: Path) -> list[tuple[str, Path]]:
    entries: list[tuple[str, Path]] = []
    outline = source / "icons" / "outline"
    filled = source / "icons" / "filled"
    for path in sorted(outline.glob("*.svg")):
        entries.append((pascal(path.stem), path))
    for path in sorted(filled.glob("*.svg")):
        entries.append((pascal(path.stem) + "Filled", path))
    return entries


def write_tarball(svg_dir: Path, version: str) -> Path:
    archive = ROOT / "assets" / f"tabler-icons-{version}.tar.gz"
    archive.parent.mkdir(parents=True, exist_ok=True)
    files = sorted(svg_dir.glob("*.svg"))
    with tarfile.open(archive, "w:gz") as tar:
        for path in files:
            tar.add(path, arcname=path.name)
    return archive


def copy_license(source: Path) -> None:
    for candidate in (source / "LICENSE", source.parent / "LICENSE"):
        if candidate.is_file():
            LICENSE_DEST.write_text(candidate.read_text(encoding="utf-8"), encoding="utf-8")
            return
    raise SystemExit("Tabler LICENSE not found in @tabler/icons package")


def remove_old_archives(version: str) -> None:
    assets = ROOT / "assets"
    for path in assets.glob("tabler-icons-*.tar.gz"):
        if path.name != f"tabler-icons-{version}.tar.gz":
            path.unlink()


def main() -> None:
    source = find_tabler_icons()
    pkg_text = (source / "package.json").read_text(encoding="utf-8")
    m = re.search(r'"version"\s*:\s*"([^"]+)"', pkg_text)
    ver = m.group(1) if m else "unknown"
    archive = ROOT / "assets" / f"tabler-icons-{ver}.tar.gz"
    if (
        VERSION_FILE.is_file()
        and VERSION_FILE.read_text(encoding="utf-8").strip() == ver
        and archive.is_file()
    ):
        print(f"tabler @{ver} already bundled")
        return

    DEST.mkdir(parents=True, exist_ok=True)
    seen_variants: set[str] = set()
    seen_files: set[str] = set()
    added = updated = skipped = 0

    for variant, path in collect_entries(source):
        base_variant = variant
        counter = 2
        while variant in seen_variants:
            variant = f"{base_variant}{counter}"
            counter += 1
        seen_variants.add(variant)

        file_name = kebab_from_variant(variant)
        base_file = file_name
        counter = 2
        while file_name in seen_files:
            file_name = base_file[:-4] + f"-{counter}.svg"
            counter += 1
        seen_files.add(file_name)

        target = DEST / file_name
        data = path.read_bytes()
        if not target.is_file():
            target.write_bytes(data)
            added += 1
        elif target.read_bytes() != data:
            target.write_bytes(data)
            updated += 1
        else:
            skipped += 1

    archive = write_tarball(DEST, ver)
    VERSION_FILE.write_text(ver + "\n", encoding="utf-8")
    copy_license(source)
    remove_old_archives(ver)

    size_mb = archive.stat().st_size / (1024 * 1024)
    print(
        f"tabler @{ver}: +{added} added, ~{updated} updated, ={skipped} skipped, "
        f"total={len(seen_files)}, archive={archive.name} ({size_mb:.2f} MiB)"
    )


if __name__ == "__main__":
    main()