"""Validate the release files against a base version and print the current version."""

import json
import re
import sys
import tomllib
from pathlib import Path


def version(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", value):
        raise SystemExit(f"Invalid stable version: {value!r}")
    parts = tuple(map(int, value.split(".")))
    if ".".join(map(str, parts)) != value:
        raise SystemExit(f"Invalid stable version: {value!r}")
    return parts


def check(base):
    current = json.loads(Path(".release-please-manifest.json").read_text())["."]
    if version(current) < version(base):
        raise SystemExit(f"Refusing release downgrade from {base} to {current}")

    workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]
    tauri = json.loads(Path("src-tauri/tauri.conf.json").read_text())
    packages = tomllib.loads(Path("Cargo.lock").read_text())["package"]
    versions = {"Cargo.toml": workspace["version"], "tauri.conf.json": tauri["version"]}
    versions.update({p["name"]: p["version"] for p in packages if "source" not in p})
    for source, actual in versions.items():
        if actual != current:
            raise SystemExit(f"{source} has version {actual}, expected {current}")
    return current


if __name__ == "__main__":
    print(check(sys.argv[1]))
