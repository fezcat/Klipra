"""Collect pinned Windows dependencies and deduplicate their license texts."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

target = "x86_64-pc-windows-msvc"


def cargo(*args):
    return subprocess.check_output(
        ["cargo", *args, "--locked", "--offline"], encoding="utf-8"
    )


metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))
deps = {
    line.split(" (")[0]
    for line in cargo("tree", "--prefix", "none", "--target", target,
                      "--edges", "normal,build").splitlines()
}
texts = {}
entries = []
for package in sorted(metadata["packages"], key=lambda p: p["id"]):
    name = package["name"]
    key = f"{name} v{package['version']}"
    if key not in deps:
        continue
    deps.remove(key)
    if name == "Klipra":
        continue
    root = Path(package["manifest_path"]).parent
    paths = []
    for path in sorted(root.iterdir()):
        if path.name.lower().startswith(("licen", "copying", "notice", "copyright")):
            paths.extend(sorted(p for p in path.rglob("*") if p.is_file())
                         if path.is_dir() else [path])
    if not paths:
        fallback = "lyon" if name.startswith("lyon_") else name
        paths = [Path(__file__).parent / "notices" / (fallback + ".txt")]
    ids = []
    for path in paths:
        text = path.read_text(encoding="utf-8-sig").strip()
        if not text:
            raise ValueError(f"Empty license for {key}")
        identifier = hashlib.sha256(text.encode()).hexdigest()[:16]
        texts[identifier] = text
        ids.append(identifier)
    entries.append(f"{key} | {package['license']} | {', '.join(ids)}\n"
                   f"https://crates.io/crates/{name}/{package['version']}")
if deps:
    raise ValueError(f"Missing package metadata for {deps}")
out = ["Klipra | Rust dependencies for Windows x64, including build tools",
       "Each entry lists its declared license expression and the IDs of the texts below.",
       *entries, *(f"[{key}]\n{text}" for key, text in texts.items())]
Path(sys.argv[1]).write_text("\n\n".join(out) + "\n", encoding="utf-8")
print(f"{len(entries)} dependencies, {len(texts)} unique notices")
