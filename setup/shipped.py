#!/usr/bin/env python3
"""./formportal shipped: every Form app release, for Latest updates on Updates (from the launch on 5 November 2026)
and for each app's Versions tab, which links every version older than the catalogue's five to its GitHub release.

  (no arguments)    read every version that formcompiler's releases.json has listed in its history, at the time
                    it was published, add any version tagged in an app's own repository that no copy of
                    releases.json caught (at the tag's date), leave out the versions formcompiler's yanked.json
                    withdrew for good and the apps whose release day in catalog/schedule.json has not come,
                    and write frontend/shipped.json
  --check           print what would be written and change nothing
  --pages FILE      take the release pages from FILE (lines of repository, tag and page address, tab-separated)
                    instead of asking GitHub with gh
  --no-pages        check no release page: every version is written unchecked, and the Versions tab shows it
                    with no link of its own (for a machine without gh)

Each version is marked "page" only when its app repository has a published GitHub release for it, as gh api
repos/<repository>/releases answers (needs gh, signed in), so the Versions tab never links to a page that is not
there; a version with no release (a deleted one) is still listed, with no link.

A version is one release however many times its build was run. Needs git and network access to github.com; reads
public repositories without a sign-in. Run it before a release, then cd frontend && npm run build, rebuild the three
demos (demo/README.md), look at Updates, then commit.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PRODUCTS = ROOT / "catalog" / "products.json"
SCHEDULE = ROOT / "catalog" / "schedule.json"
OUT = ROOT / "frontend" / "shipped.json"
SINCE = datetime(2026, 11, 5, 5, 0, tzinfo=timezone.utc)
ORG = "https://github.com/nodemode-dev/"
COMPILER = ORG + "formcompiler"
ALIAS = {"formportal": "formai", "formskill": "formskills", "formslide": "formdeck"}
TAG = re.compile(r"^v([0-9]+\.[0-9]+\.[0-9]+)$")
RELISTED = re.compile(r"listed again", re.I)
NO_PAGES = Path("--no-pages")


class Stop(Exception):
    pass


def read_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Stop(f"{path} could not be read: {error}")


def git(*args: str, cwd: Path | None = None) -> str:
    done = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, env={"GIT_TERMINAL_PROMPT": "0", "PATH": "/usr/bin:/bin:/usr/local/bin:/opt/homebrew/bin"})
    if done.returncode != 0:
        raise Stop((done.stderr.strip().splitlines() or [f"git {args[0]} failed"])[-1])
    return done.stdout


def when(text: str) -> datetime:
    return datetime.fromisoformat(text.replace("Z", "+00:00")).astimezone(timezone.utc)


def stamp(at: datetime) -> str:
    return at.strftime("%Y-%m-%dT%H:%M:%SZ")


def tags(app: str, repository: str, work: Path) -> dict[str, datetime]:
    folder = work / app
    git("init", "-q", "--bare", str(folder))
    git("fetch", "-q", "--filter=tree:0", "--depth=1", "--no-tags", repository, "+refs/tags/v*:refs/tags/v*", cwd=folder)
    found = {}
    for line in git("for-each-ref", "--format=%(refname:short)\t%(creatordate:iso-strict)", "refs/tags", cwd=folder).splitlines():
        name, _, at = line.partition("\t")
        match = TAG.match(name)
        if match and at:
            found[match.group(1)] = when(at)
    return found


def compiler(work: Path) -> tuple[dict[tuple[str, str], datetime], set[tuple[str, str]]]:
    folder = work / "formcompiler"
    git("clone", "-q", "--filter=blob:none", "--no-checkout", COMPILER, str(folder))
    listed: dict[tuple[str, str], datetime] = {}
    for commit in git("log", "--format=%H", "--", "releases.json", cwd=folder).split():
        document = json.loads(git("show", f"{commit}:releases.json", cwd=folder))
        for product in document.get("products", []):
            app = ALIAS.get(product["id"], product["id"])
            for latest in (product.get("channels") or {}).values():
                for release in [latest, *(latest.get("history") or [])]:
                    key, at = (app, release["version"]), when(release["published"])
                    if key not in listed or at < listed[key]:
                        listed[key] = at
    yanked = json.loads(git("show", "HEAD:yanked.json", cwd=folder) or "{}").get("yanked", [])
    gone = {(ALIAS.get(row["app"], row["app"]), row["version"]) for row in yanked if not RELISTED.search(row.get("reason", ""))}
    return listed, gone


def pages_from_gh(apps: list[dict]) -> set[tuple[str, str]]:
    found: set[tuple[str, str]] = set()
    for p in apps:
        repository = p["repository"].rstrip("/")[len("https://github.com/"):]
        try:
            done = subprocess.run(["gh", "api", "--paginate", f"repos/{repository}/releases?per_page=100", "-q", ".[] | select(.draft | not) | .tag_name"], capture_output=True, text=True)
        except FileNotFoundError:
            raise Stop("gh is not installed; install it and sign in (gh auth login), or give --pages FILE")
        if done.returncode != 0:
            raise Stop(f"gh api repos/{repository}/releases failed: {(done.stderr.strip().splitlines() or ['no answer'])[-1]}")
        for tag in done.stdout.split():
            match = TAG.match(tag)
            if match:
                found.add((p["id"], match.group(1)))
    return found


def pages_from_file(path: Path, apps: list[dict]) -> set[tuple[str, str]]:
    by_repository = {p["repository"].rstrip("/")[len("https://github.com/"):].lower(): p["id"] for p in apps}
    found: set[tuple[str, str]] = set()
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise Stop(f"{path} could not be read: {error}")
    for line in lines:
        cells = line.split("\t")
        if len(cells) < 2:
            continue
        repository = cells[0].strip().lower()
        repository = repository if "/" in repository else f"nodemode-dev/{repository}"
        match = TAG.match(cells[1].strip())
        if match and repository in by_repository:
            found.add((by_repository[repository], match.group(1)))
    return found


def out_now(now: datetime) -> list[dict]:
    days: dict[str, datetime] = {}
    for group in read_json(SCHEDULE)["releases"]:
        if group.get("at") and not group.get("sealed"):
            for app in group.get("apps", []):
                days.setdefault(ALIAS.get(app, app), when(group["at"]))
    return [p for p in read_json(PRODUCTS)["products"] if (p.get("repository") or "").startswith(ORG) and days.get(p["id"], now) <= now]


def shipped(now: datetime, pages_file: Path | None) -> tuple[list[dict], list[str]]:
    apps = out_now(now)
    pages = None if pages_file == NO_PAGES else pages_from_file(pages_file, apps) if pages_file else pages_from_gh(apps)
    ids = {p["id"] for p in apps}
    notes: list[str] = []
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        listed, gone = compiler(work)
        with ThreadPoolExecutor(max_workers=8) as pool:
            jobs = {p["id"]: pool.submit(tags, p["id"], p["repository"].rstrip("/"), work) for p in apps}
        found = {key: at for key, at in listed.items() if key[0] in ids}
        for app, job in jobs.items():
            try:
                for version, at in job.result().items():
                    found.setdefault((app, version), at)
            except Stop as error:
                notes.append(f"{app}: {error}")
    rows = [{"app": app, "version": version, "at": stamp(at), **({} if pages is None else {"page": (app, version) in pages})} for (app, version), at in found.items() if (app, version) not in gone and at <= now]
    return sorted(rows, key=lambda r: (r["at"], r["app"], r["version"])), notes


def main(argv: list[str]) -> int:
    check = "--check" in argv
    pages_file: Path | None = None
    rest = [a for a in argv if a != "--check"]
    if rest == ["--no-pages"]:
        pages_file = NO_PAGES
    elif rest[:1] == ["--pages"] and len(rest) == 2:
        pages_file = Path(rest[1])
    elif rest:
        print(__doc__)
        return 2
    now = datetime.now(timezone.utc)
    try:
        rows, notes = shipped(now, pages_file)
    except Stop as error:
        print(f"shipped: {error}", file=sys.stderr)
        return 1
    for note in notes:
        print(f"shipped: {note}", file=sys.stderr)
    if notes:
        print("shipped: nothing written, since some apps could not be read", file=sys.stderr)
        return 1
    document = {"format": "formportal-shipped", "format_version": 1, "since": stamp(SINCE), "generated": stamp(now), "releases": rows}
    since = [r for r in rows if r["at"] >= stamp(SINCE)]
    print(f"{len(rows)} releases of {len({r['app'] for r in rows})} apps, {len(since)} of them since {SINCE:%d %B %Y}, {sum(1 for r in rows if r.get('page'))} with a GitHub release page, read {now:%Y-%m-%d %H:%M} UTC")
    if not check:
        OUT.write_text(json.dumps(document, indent=1) + "\n", encoding="utf-8")
        print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
