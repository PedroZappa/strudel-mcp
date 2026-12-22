#!/usr/bin/env python3
"""Stage license text files for the resolved Rust and npm dependency graph.

Reads `cargo metadata --format-version 1 --locked` and installed npm
`package.json` files, copies every license text found in those packages under
the output directory, and writes an INDEX.md inventory. No license text is
synthesized: packages that ship none are listed explicitly in INDEX.md.
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
from pathlib import Path

LICENSE_PREFIXES = ("license", "licence", "copying", "unlicense")
SKIP_PARTS = {".bin", ".build", "dist", "prebuilds"}


def license_files(directory: Path) -> list[Path]:
    return sorted(
        entry
        for entry in directory.iterdir()
        if entry.is_file()
        and entry.name.lower().startswith(LICENSE_PREFIXES)
    )


def copy_license_files(
    files: list[Path], dest_dir: Path, out_root: Path
) -> list[str]:
    dest_dir.mkdir(parents=True, exist_ok=True)
    relative: list[str] = []
    for src in files:
        dst = dest_dir / src.name
        shutil.copyfile(src, dst)
        relative.append(dst.relative_to(out_root).as_posix())
    return relative


def rust_packages(root: Path) -> list[dict[str, object]]:
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked"],
            cwd=root,
        )
    )
    return metadata["packages"]


def npm_packages(root: Path) -> list[dict[str, object]]:
    node_modules = root / "node_modules"
    if not node_modules.is_dir():
        return []
    candidates: dict[tuple[str, str], tuple[int, Path, dict[str, object]]] = {}
    for pkg_json in sorted(node_modules.rglob("package.json")):
        if SKIP_PARTS.intersection(pkg_json.parts):
            continue
        try:
            data = json.loads(pkg_json.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        name, version = data.get("name"), data.get("version")
        if not name or not version:
            continue
        key = (str(name), str(version))
        has_license = bool(license_files(pkg_json.parent))
        rank = 0 if has_license else 1
        existing = candidates.get(key)
        if existing is None or (rank, len(pkg_json.parts)) < (
            existing[0],
            len(existing[1].parts),
        ):
            candidates[key] = (rank, pkg_json, data)
    return [
        {"name": name, "version": version, "license": data.get("license"), "dir": pkg_json.parent}
        for (name, version), (_, pkg_json, data) in sorted(candidates.items())
    ]


def table_rows(entries: list[dict[str, object]]) -> list[str]:
    rows = ["| Package | Version | Declared license | License text file(s) |", "| --- | --- | --- | --- |"]
    for entry in entries:
        files = ", ".join(f"`{path}`" for path in entry["files"]) or "— none in package —"
        rows.append(
            f"| `{entry['name']}` | {entry['version']} | {entry['license'] or '—'} | {files} |"
        )
    return rows


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    out_root = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "dist/strudel-mcp/licenses"
    rust_entries: list[dict[str, object]] = []
    npm_entries: list[dict[str, object]] = []

    for pkg in rust_packages(root):
        directory = Path(pkg["manifest_path"]).parent
        files = license_files(directory)
        copied = copy_license_files(files, out_root / "rust" / f"{pkg['name']}-{pkg['version']}", out_root)
        rust_entries.append(
            {
                "name": pkg["name"],
                "version": pkg["version"],
                "license": pkg.get("license"),
                "files": copied,
            }
        )

    for pkg in npm_packages(root):
        files = license_files(pkg["dir"])
        copied = copy_license_files(files, out_root / "npm" / f"{pkg['name']}-{pkg['version']}", out_root)
        npm_entries.append(
            {
                "name": pkg["name"],
                "version": pkg["version"],
                "license": pkg.get("license"),
                "files": copied,
            }
        )

    all_entries = rust_entries + npm_entries
    with_text = sum(1 for entry in all_entries if entry["files"])
    missing = [entry for entry in all_entries if not entry["files"]]

    lines = [
        "# Third-party license text index",
        "",
        f"Collected from `cargo metadata --format-version 1 --locked` and installed npm packages.",
        f"{with_text} of {len(all_entries)} packages ship a license text file; declared SPDX",
        "expressions are reproduced as-is.",
        "",
        "Workspace crates (`strudel-core`, `strudel-integrations`, `strudel-mcp`) are covered",
        "by the root `LICENSE` file. Packages marked below as having no license text ship only",
        "their declared SPDX expression in package metadata.",
        "",
        "## Rust dependencies",
        "",
        *table_rows(rust_entries),
        "",
        "## npm dependencies",
        "",
        *table_rows(npm_entries),
        "",
        "## Packages without a license text file",
        "",
    ]
    if missing:
        for entry in missing:
            lines.append(
                f"- `{entry['name']}` {entry['version']} — declared `{entry['license'] or '—'}`"
            )
    else:
        lines.append("- None.")
    lines.append("")

    (out_root / "INDEX.md").write_text("\n".join(lines), encoding="utf-8")
    print(f"Staged {with_text}/{len(all_entries)} license text sets in {out_root}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
