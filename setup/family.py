#!/usr/bin/env python3
"""./formportal family: the Form family as Home shows it, kept by the owners (nodemode-ai and gbarnai).

  status            the family size, the apps in the registry, and the "?" tiles left for apps not announced yet
  size <n>          set the family size Home counts ("X of <n> out"); every app not yet in the registry is a "?" tile
  add <id> --site <formai.studio checkout> --category <category> [--group <schedule label>] [--grow]
                    bring one app in from the website's catalogue: its registry row, its page, its dark and light
                    icons, its colour, its Apps category and a LICENSES.md row; --group puts its id in that schedule
                    group (and takes its name out of the group's names); --grow raises the size by one when no "?"
                    tile is left. Nothing is written when anything is missing.

Categories: image, media, design, document, video, audio, 3d, web, code, agentic, language, tools, extensions.
After add: cd frontend && npm run build, rebuild the three demos (demo/README.md), look at Home, then commit.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FAMILY = ROOT / "frontend" / "family.json"
PRODUCTS = ROOT / "catalog" / "products.json"
SCHEDULE = ROOT / "catalog" / "schedule.json"
HUES = ROOT / "design" / "app-hues.json"
LICENCES = ROOT / "LICENSES.md"
MARKUP = ROOT / "frontend" / "markup.ts"
PACKAGE = ROOT / "frontend" / "package.json"


class Stop(Exception):
    pass


def read_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Stop(f"{path} could not be read: {error}")


def categories() -> list[str]:
    block = re.search(r"const CATEGORIES[^=]*=\s*\[(.*?)\];", MARKUP.read_text(encoding="utf-8"), re.S)
    if not block:
        raise Stop(f"{MARKUP} has no CATEGORIES table")
    return re.findall(r'\["([a-z0-9]+)",', block.group(1))


def registry() -> list[dict]:
    return read_json(PRODUCTS)["products"]


def counted(products: list[dict]) -> int:
    return len([p for p in products if p.get("id") != "formai"]) + 1


def write_family(family: dict) -> None:
    FAMILY.write_text(json.dumps(family, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def status() -> int:
    family = read_json(FAMILY)
    products = registry()
    have = counted(products)
    print(f"family size {family['size']}: {have} in the registry (FormPortal included), {family['size'] - have} shown as ?")
    for app_id, category in sorted((family.get("categories") or {}).items()):
        print(f"  category from family.json: {app_id} -> {category}")
    return 0


def size(value: str) -> int:
    try:
        n = int(value)
    except ValueError:
        raise Stop(f"the size must be a whole number, not {value!r}")
    have = counted(registry())
    if n < have:
        raise Stop(f"the registry already holds {have} apps with FormPortal, so the family cannot be {n}")
    family = read_json(FAMILY)
    family["size"] = n
    write_family(family)
    print(f"family size {n}: {have} in the registry, {n - have} shown as ?")
    return 0


def row_text(row: dict) -> str:
    lines = json.dumps(row, indent=2, ensure_ascii=False).splitlines()
    return "\n".join("    " + line for line in lines)


def insert_before_end(text: str, end: str, piece: str, where: Path) -> str:
    at = text.rfind(end)
    if at < 0:
        raise Stop(f"{where} does not end as expected")
    return text[:at] + piece + text[at:]


def hue_of(site: Path, app_id: str) -> str:
    tokens = (site / "design" / "tokens.css").read_text(encoding="utf-8")
    found = re.search(r'\[data-product="' + re.escape(app_id) + r'"\],\s*\[data-tint="([0-9a-f]{6})"\]', tokens)
    if not found:
        raise Stop(f"the site's design/tokens.css has no hue for {app_id}; the site gives each app its hue first")
    return "#" + found.group(1)


def schedule_text(text: str, label: str, app_id: str, name: str) -> str:
    lines = text.split("\n")
    hits = [i for i, line in enumerate(lines) if f'"label": {json.dumps(label)}' in line]
    if len(hits) != 1:
        raise Stop(f"catalog/schedule.json has {len(hits)} groups labelled {label!r}; give one that is there once")
    line = lines[hits[0]]
    apps = re.search(r'"apps": \[([^\]]*)\]', line)
    if not apps:
        raise Stop(f"the group {label!r} in catalog/schedule.json has no apps list on its line")
    ids = re.findall(r'"([^"]+)"', apps.group(1))
    if app_id not in ids:
        ids.append(app_id)
    line = line[: apps.start()] + '"apps": [' + ", ".join(json.dumps(i) for i in ids) + "]" + line[apps.end():]
    names = re.search(r', "names": \[([^\]]*)\]', line)
    if names:
        kept = [n for n in re.findall(r'"([^"]+)"', names.group(1)) if n != name]
        line = line[: names.start()] + (', "names": [' + ", ".join(json.dumps(n) for n in kept) + "]" if kept else "") + line[names.end():]
    lines[hits[0]] = line
    return "\n".join(lines)


def add(args: list[str]) -> int:
    if not args or args[0].startswith("--"):
        raise Stop("give the app's id: ./formportal family add <id> --site <formai.studio checkout> --category <category>")
    app_id, rest = args[0], args[1:]
    options: dict[str, str] = {}
    grow = False
    while rest:
        flag = rest.pop(0)
        if flag == "--grow":
            grow = True
        elif flag in ("--site", "--category", "--group") and rest:
            options[flag[2:]] = rest.pop(0)
        else:
            raise Stop(f"unknown or incomplete option {flag}")
    if "site" not in options or "category" not in options:
        raise Stop("--site and --category are both needed")
    site = Path(options["site"]).expanduser().resolve()
    category = options["category"]
    if category not in categories():
        raise Stop(f"{category!r} is not a category; use one of {', '.join(categories())}")

    products = registry()
    if any(p.get("id") == app_id for p in products):
        raise Stop(f"{app_id} is already in catalog/products.json")
    site_rows = {p.get("id"): p for p in read_json(site / "catalog" / "products.json")["products"]}
    row = site_rows.get(app_id)
    if not row:
        raise Stop(f"{app_id} is not in {site}/catalog/products.json; the website registers an app first")
    page = site / "catalog" / "apps" / f"{app_id}.json"
    icons = [site / "site" / "frontend" / "public" / "media" / "icons" / f"{app_id}{look}-256.webp" for look in ("", "-light")]
    missing = [str(p) for p in (page, *icons) if not p.is_file()]
    if missing:
        raise Stop("missing from the website checkout: " + ", ".join(missing))
    hue = hue_of(site, app_id)

    family = read_json(FAMILY)
    have = counted(products) + 1
    if have > family["size"]:
        if not grow:
            raise Stop(f"no ? tile is left: the family is {family['size']} and {app_id} would make {have}; add --grow, or ./formportal family size <n> first")
        family["size"] = have

    product_text = PRODUCTS.read_text(encoding="utf-8")
    product_text = insert_before_end(product_text, "\n  ]\n}", ",\n" + row_text(row), PRODUCTS)
    hues = read_json(HUES)
    hue_text = HUES.read_text(encoding="utf-8")
    if app_id not in hues:
        hue_text = insert_before_end(hue_text, "\n}", f",\n  {json.dumps(app_id)}: {json.dumps(hue)}", HUES)
    schedule_new = None
    if "group" in options:
        schedule_new = schedule_text(SCHEDULE.read_text(encoding="utf-8"), options["group"], app_id, row.get("name", app_id))

    name = row.get("name", app_id)
    licence = row.get("licence", "")
    repository = row.get("repository", "").replace("https://github.com/", "")
    version = read_json(PACKAGE).get("version", "")
    terms = "as here" if licence == "GPL-3.0-only" else "compatible with GPL-3.0-only here"
    licence_row = (
        f"| The {name} icon, dark and light, from the owner's {name} app tile artwork as formai.studio serves it at 256 px "
        f"(`site/frontend/public/media/icons/{app_id}-256.webp`, `{app_id}-light-256.webp`) (the owner's own artwork) | {version} | "
        f"{licence} in {name} ({repository}), {terms} | frontend/public/apps/{app_id}.webp, {app_id}-light.webp |"
    )
    licence_lines = LICENCES.read_text(encoding="utf-8").split("\n")
    icon_rows = [i for i, line in enumerate(licence_lines) if line.startswith("| The ") and " icon, dark and light" in line]
    if not icon_rows:
        raise Stop("LICENSES.md has no icon rows to follow")
    licence_lines.insert(icon_rows[-1] + 1, licence_row)

    family.setdefault("categories", {})[app_id] = category
    PRODUCTS.write_text(product_text, encoding="utf-8")
    HUES.write_text(hue_text, encoding="utf-8")
    if schedule_new is not None:
        SCHEDULE.write_text(schedule_new, encoding="utf-8")
    shutil.copyfile(page, ROOT / "catalog" / "apps" / f"{app_id}.json")
    shutil.copyfile(icons[0], ROOT / "frontend" / "public" / "apps" / f"{app_id}.webp")
    shutil.copyfile(icons[1], ROOT / "frontend" / "public" / "apps" / f"{app_id}-light.webp")
    LICENCES.write_text("\n".join(licence_lines), encoding="utf-8")
    write_family(family)

    print(f"{name} added: registry row, page, icons, colour {hue}, category {category}" + (f", schedule group {options['group']}" if "group" in options else ""))
    print(f"family size {family['size']}: {have} in the registry, {family['size'] - have} shown as ?")
    print("next: cd frontend && npm run build; rebuild the three demos (demo/README.md); look at Home; commit")
    return 0


def main(argv: list[str]) -> int:
    try:
        if not argv or argv[0] in ("-h", "--help", "help"):
            print(__doc__)
            return 0
        if argv[0] == "status" and len(argv) == 1:
            return status()
        if argv[0] == "size" and len(argv) == 2:
            return size(argv[1])
        if argv[0] == "add":
            return add(argv[1:])
        print(__doc__)
        return 2
    except Stop as stop:
        print(f"STOP: {stop}. Nothing was written.", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
