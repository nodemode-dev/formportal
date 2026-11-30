"""Rust crates for setup/notices.py: the locked closure of the desktop app and each crate's licence files."""

import glob
import json
import os
import subprocess
import tomllib
from typing import Dict, List, Optional, Tuple

ROOT_CRATE = "formportal"
LICENCE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE", "AUTHORS")
Crate = Tuple[str, str]
SOURCE_FILE = "SOURCE.txt"


def locked_crates(lock_path: str, root_crate: str = ROOT_CRATE) -> List[Crate]:
    with open(lock_path, "rb") as handle:
        packages = tomllib.load(handle)["package"]
    versions: Dict[str, List[str]] = {}
    for package in packages:
        versions.setdefault(package["name"], []).append(package["version"])
    by_key = {(p["name"], p["version"]): p for p in packages}
    root = next(p for p in packages if p["name"] == root_crate)
    seen, queue = set(), [(root["name"], root["version"])]
    while queue:
        key = queue.pop()
        for spec in by_key[key].get("dependencies", []):
            dep = _dependency(spec, versions)
            if dep not in seen:
                seen.add(dep)
                queue.append(dep)
    return sorted(crate for crate in seen if "source" in by_key[crate])


def _dependency(spec: str, versions: Dict[str, List[str]]) -> Crate:
    parts = spec.split(" ")
    if len(parts) >= 2:
        return parts[0], parts[1]
    return parts[0], versions[parts[0]][0]


def cargo_metadata(repo: str, offline: bool) -> Dict[Crate, dict]:
    cargo = os.environ.get("CARGO", "cargo")
    command = [cargo, "metadata", "--format-version", "1", "--locked"] + (["--offline"] if offline else [])
    try:
        done = subprocess.run(command, cwd=repo, capture_output=True, text=True, check=True, timeout=900)
    except (OSError, subprocess.SubprocessError):
        return {}
    return {(p["name"], p["version"]): p for p in json.loads(done.stdout)["packages"]}


def _registry_manifest(crate: Crate) -> Optional[str]:
    home = os.environ.get("CARGO_HOME", os.path.join(os.path.expanduser("~"), ".cargo"))
    found = glob.glob(os.path.join(home, "registry", "src", "*", f"{crate[0]}-{crate[1]}", "Cargo.toml"))
    return found[0] if found else None


def _from_manifest(path: str) -> dict:
    with open(path, "rb") as handle:
        package = tomllib.load(handle).get("package", {})
    return {"license": package.get("license"), "license_file": package.get("license-file"),
            "repository": package.get("repository"), "manifest_path": path}


def describe(crate: Crate, metadata: Dict[Crate, dict]) -> dict:
    meta = metadata.get(crate)
    if meta is None:
        manifest = _registry_manifest(crate)
        meta = _from_manifest(manifest) if manifest else {}
    folder = os.path.dirname(meta["manifest_path"]) if meta.get("manifest_path") else None
    files = _licence_files(folder, meta.get("license_file")) if folder and os.path.isdir(folder) else []
    return {
        "licence": meta.get("license") or ("see licence file" if meta.get("license_file") else "unknown here"),
        "source": meta.get("repository") or f"https://crates.io/crates/{crate[0]}/{crate[1]}",
        "files": files,
        "state": "files" if files else ("no-files" if folder and os.path.isdir(folder) else "missing"),
    }


def _licence_files(folder: str, named: Optional[str]) -> List[Tuple[str, str]]:
    names = sorted(name for name in os.listdir(folder) if name.upper().startswith(LICENCE_PREFIXES)
                   and os.path.isfile(os.path.join(folder, name)))
    if named and named not in names and os.path.isfile(os.path.join(folder, named)):
        names.append(named)
    files = []
    for name in names:
        with open(os.path.join(folder, name), "r", encoding="utf-8", errors="replace") as handle:
            files.append((name, handle.read()))
    return files


def vendored_texts(texts_root: str, crate: Crate) -> Optional[Tuple[List[Tuple[str, str]], str]]:
    """The licence files kept in setup/licence_texts/<name>-<version>/ for a crate that publishes none, and where they came from."""
    folder = os.path.join(texts_root, f"{crate[0]}-{crate[1]}")
    source_path = os.path.join(folder, SOURCE_FILE)
    if not os.path.isfile(source_path):
        return None
    files = []
    for name in sorted(os.listdir(folder)):
        if name != SOURCE_FILE and os.path.isfile(os.path.join(folder, name)):
            with open(os.path.join(folder, name), "r", encoding="utf-8", errors="replace") as handle:
                files.append((name, handle.read()))
    with open(source_path, "r", encoding="utf-8", errors="replace") as handle:
        source = handle.read()
    return (files, _vendored_note(source, f"setup/licence_texts/{crate[0]}-{crate[1]}")) if files else None


def _source_fields(source: str) -> Dict[str, str]:
    fields: Dict[str, str] = {}
    for line in source.splitlines():
        if ": " in line and not line.startswith(" "):
            key, value = line.split(": ", 1)
            fields.setdefault(key.strip(), value.strip())
    return fields


def _vendored_note(source: str, rel: str) -> str:
    fields = _source_fields(source)
    if fields.get("Ref"):
        where = f"{fields.get('Repository', 'its repository')} at {fields['Ref']}"
        folder = fields.get("Package folder in the repository")
        origin = f"taken from {where}" + (f" (package folder {folder})" if folder else "")
    elif fields.get("Standard text"):
        holders = fields.get("Copyright holders named in the metadata")
        origin = (f"reconstructed from the SPDX {fields.get('Declared licence', 'licence')} text "
                  f"({fields['Standard text']})" + (f" with the holders {holders}" if holders else ""))
    else:
        origin = "taken from the source recorded beside it"
    return (f"The published crate carries no licence file; the text below was {origin}. It is kept in {rel}, "
            f"whose {SOURCE_FILE} records where each file came from.")
