import json
import pathlib
import subprocess
import sys

target, output = sys.argv[1], pathlib.Path(sys.argv[2])
data = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target]))
used = {node["id"] for node in data["resolve"]["nodes"]}
prefixes = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "OFL", "UFL", "COPYRIGHT")
parts = ["Third-party software used by Bootloom\n",
         "SQLite, bundled through libsqlite3-sys, is in the public domain.\n"]
for package in sorted(data["packages"], key=lambda p: (p["name"], p["version"])):
    if package["id"] not in used or package["source"] is None:
        continue
    root = pathlib.Path(package["manifest_path"]).parent
    parts.append(f"\n{'=' * 72}\n{package['name']} {package['version']}\n"
                 f"License: {package['license'] or 'see files below'}\n{package['repository'] or ''}\n")
    files = sorted(f for f in root.rglob("*") if f.is_file() and f.name.upper().startswith(prefixes))
    for file in files:
        parts.append(f"\n--- {file.relative_to(root).as_posix()} ---\n{file.read_text(errors='replace')}\n")
    if not files:
        parts.append("The published package contains no license file.\n")
output.write_text("".join(parts), encoding="utf-8")
