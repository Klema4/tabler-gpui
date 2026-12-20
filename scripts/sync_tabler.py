#!/usr/bin/env python3
"""Copy outline + filled Tabler SVGs from @tabler/icons into assets/svgs/."""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "assets" / "svgs"
MARKER = DEST / ".version"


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


def main() -> None:
    source = find_tabler_icons()
    version = (source / "package.json").read_text(encoding="utf-8")
    m = re.search(r'"version"\s*:\s*"([^"]+)"', version)
    ver = m.group(1) if m else "unknown"
    if MARKER.is_file() and MARKER.read_text(encoding="utf-8").strip() == ver:
        print(f"tabler @{ver} already synced")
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

    MARKER.write_text(ver + "\n", encoding="utf-8")
    print(
        f"tabler @{ver}: +{added} added, ~{updated} updated, ={skipped} skipped, "
        f"total={len(seen_files)}"
    )


if __name__ == "__main__":
    main()