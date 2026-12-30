#!/usr/bin/env python3
"""./formportal scores: the FormBench scores built into FormPortal, shown on Benchmarks until formai.tools is read.

  (no arguments)    read https://formai.tools/benchmarks/data/scores.json and write core/data/scores.json
  --from FILE       take them from FILE instead (the site's own build, before it is published)
  --check           print what would be written and change nothing

An older release than the one already here is refused. Run it before a release, then
cargo test -p formportal-core --test benchmarks (which reads the file as FormPortal does), cd frontend && npm run
build, rebuild the three demos (demo/README.md), look at Benchmarks, then commit.
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "core" / "data" / "scores.json"
SOURCE = "https://formai.tools/benchmarks/data/scores.json"
MOST = 256 * 1024


class Stop(Exception):
    pass


def release_order(document: dict) -> tuple:
    return tuple(int(part) for part in str(document["release"]).split(".")), str(document["built"])


def read(source: str | None) -> dict:
    try:
        if source:
            body = Path(source).read_bytes()
        else:
            with urllib.request.urlopen(urllib.request.Request(SOURCE, headers={"User-Agent": "FormPortal", "Accept": "application/json"}), timeout=20) as answer:
                body = answer.read(MOST + 1)
    except OSError as error:
        raise Stop(f"{source or SOURCE} could not be read: {error}")
    if len(body) > MOST:
        raise Stop(f"the scores are over {MOST // 1024} KB, more than FormPortal reads")
    try:
        document = json.loads(body)
        good = document["format"] == "formai-scores" and document["format_version"] == 1 and len(document["apps"]) > 0
        release_order(document)
    except (ValueError, KeyError, TypeError) as error:
        raise Stop(f"{source or SOURCE} does not hold scores ({error!r})")
    if not good:
        raise Stop(f"{source or SOURCE} is not a formai-scores file of version 1 with apps in it")
    return document


def main(argv: list[str]) -> int:
    check = "--check" in argv
    rest = [a for a in argv if a != "--check"]
    source: str | None = None
    if rest[:1] == ["--from"] and len(rest) == 2:
        source = rest[1]
    elif rest:
        print(__doc__)
        return 2
    try:
        document = read(source)
        if OUT.is_file():
            have = json.loads(OUT.read_text(encoding="utf-8"))
            if release_order(document) < release_order(have):
                raise Stop(f"{document['release']} of {document['built']} is older than {have['release']} of {have['built']}, which is here already")
    except Stop as error:
        print(f"scores: {error}", file=sys.stderr)
        return 1
    print(f"release {document['release']}, built {document['built']}, {len(document['apps'])} apps")
    if not check:
        OUT.write_text(json.dumps(document, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
