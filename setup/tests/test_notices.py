import json
import os
import shutil
import sys
import tempfile
import unittest
from typing import Dict
from unittest import mock

sys.dont_write_bytecode = True
SETUP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SETUP)

import notices  # noqa: E402

OFL = "Copyright 2020 The Sample Project Authors\n\nSIL OPEN FONT LICENSE Version 1.1\n"
MIT = "MIT License\n\nCopyright (c) 2024 Sample\n\nPermission is hereby granted, free of charge.\n"
LOCK = """version = 4

[[package]]
name = "formportal"
version = "1.0.0"
dependencies = [
 "formportal-core",
 "itoa",
]

[[package]]
name = "formportal-core"
version = "1.0.0"
dependencies = [
 "itoa",
 "ryu",
]

[[package]]
name = "itoa"
version = "1.0.15"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "ryu"
version = "1.0.20"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "unused"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"""


def write(path: str, text: str) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def npm_lock(packages: Dict[str, dict]) -> str:
    return json.dumps({"lockfileVersion": 3, "packages": {"": {"name": "frontend"}, **packages}})


class NoticesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.base = tempfile.mkdtemp(prefix="notices-test-")
        self.repo = os.path.join(self.base, "repo")
        self.cargo_home = os.path.join(self.base, "cargo")
        write(os.path.join(self.repo, "Cargo.lock"), LOCK)
        for name, version, licence in (("itoa", "1.0.15", "MIT OR Apache-2.0"), ("ryu", "1.0.20", "Apache-2.0 OR BSL-1.0")):
            folder = os.path.join(self.cargo_home, "registry", "src", "index.crates.io-test", f"{name}-{version}")
            write(os.path.join(folder, "Cargo.toml"), f'[package]\nname = "{name}"\nversion = "{version}"\nlicense = "{licence}"\n'
                  f'repository = "https://example.org/{name}"\n')
            if name == "itoa":
                write(os.path.join(folder, "LICENSE-MIT"), MIT)
        write(os.path.join(self.repo, "frontend", "package-lock.json"), npm_lock({
            "node_modules/vite": {"version": "8.0.0", "dev": True, "license": "MIT"},
            "node_modules/tiny": {"version": "2.1.0", "license": "MIT"},
        }))
        write(os.path.join(self.repo, "frontend", "node_modules", "tiny", "LICENSE"), MIT)
        write(os.path.join(self.repo, "frontend", "public", "fonts", "Sample.woff2"), "face")
        write(os.path.join(self.repo, "frontend", "public", "fonts", "OFL.txt"), OFL)
        write(os.path.join(self.repo, "demo", "fonts", "Sample.woff2"), "face")
        write(os.path.join(self.repo, "demo", "fonts", "OFL.txt"), OFL)
        self.kept_ryu = os.path.join(self.repo, "setup", "licence_texts", "ryu-1.0.20")
        write(os.path.join(self.kept_ryu, "LICENSE-APACHE"), "Apache License\nVersion 2.0, January 2004\n")
        write(os.path.join(self.kept_ryu, "SOURCE.txt"), "Upstream licence files for this package.\n"
              "Repository: https://example.org/ryu\nRef: 0123abcd\nFiles:\n  LICENSE-APACHE: https://example.org/ryu/LICENSE-APACHE\n")
        self.env = mock.patch.dict(os.environ, {"CARGO_HOME": self.cargo_home, "CARGO": os.path.join(self.base, "no-cargo")})
        self.env.start()

    def tearDown(self) -> None:
        self.env.stop()
        shutil.rmtree(self.base)

    def generate(self) -> str:
        self.assertEqual(notices.main(["--repo", self.repo]), 0)
        with open(os.path.join(self.repo, notices.OUT_NAME), encoding="utf-8") as handle:
            return handle.read()

    def test_the_file_holds_every_shipped_crate_npm_package_and_font_with_its_text(self) -> None:
        text = self.generate()
        self.assertIn("crate: itoa 1.0.15", text)
        self.assertIn("crate: ryu 1.0.20", text)
        self.assertNotIn("crate: unused", text)
        self.assertNotIn("crate: formportal-core", text)
        self.assertIn("npm: tiny 2.1.0", text)
        self.assertNotIn("npm: vite", text)
        self.assertIn("font: frontend/public/fonts", text)
        self.assertIn("Permission is hereby granted", text)
        self.assertIn("SIL OPEN FONT LICENSE", text)
        self.assertEqual(notices.check(self.repo), [])

    def test_a_crate_without_licence_files_keeps_its_spdx_id_and_repository(self) -> None:
        shutil.rmtree(self.kept_ryu)
        text = self.generate()
        ryu = text.split("crate: ryu 1.0.20", 1)[1].split(notices.RULE, 1)[0]
        self.assertIn("Licence: Apache-2.0 OR BSL-1.0", ryu)
        self.assertIn("Source: https://example.org/ryu", ryu)
        self.assertIn("carries no licence file", ryu)

    def test_a_crate_without_licence_files_takes_the_kept_upstream_text_and_names_its_source(self) -> None:
        text = self.generate()
        ryu = text.split("crate: ryu 1.0.20", 1)[1].split(notices.RULE, 1)[0]
        self.assertIn("Apache License", ryu)
        self.assertIn("taken from https://example.org/ryu at 0123abcd", ryu)
        self.assertIn("setup/licence_texts/ryu-1.0.20", ryu)
        self.assertNotIn("SOURCE.txt ]]", ryu)
        self.assertEqual(notices.check(self.repo), [])

    def test_a_reconstructed_text_says_so(self) -> None:
        write(os.path.join(self.kept_ryu, "SOURCE.txt"), "No licence file exists upstream for this package.\n"
              "Declared licence: Apache-2.0\nStandard text: spdx/license-list-data v3.29.0\n")
        ryu = self.generate().split("crate: ryu 1.0.20", 1)[1].split(notices.RULE, 1)[0]
        self.assertIn("reconstructed from the SPDX Apache-2.0 text (spdx/license-list-data v3.29.0)", ryu)

    def test_check_fails_for_a_crate_without_text_or_a_kept_text_that_no_longer_ships(self) -> None:
        shutil.rmtree(self.kept_ryu)
        self.generate()
        write(os.path.join(self.repo, "setup", "licence_texts", "gone-0.1.0", "SOURCE.txt"), "Ref: x\n")
        self.assertEqual(notices.check(self.repo), [
            "crate ryu 1.0.20: no licence text; add its upstream files under setup/licence_texts/",
            "setup/licence_texts/gone-0.1.0 is kept for a crate that no longer ships"])

    def test_identical_texts_are_printed_once_and_read_back(self) -> None:
        text = self.generate()
        self.assertEqual(text.count("SIL OPEN FONT LICENSE"), 1)
        fonts = [s for s in notices.parse(text) if s.kind == "font"]
        self.assertEqual(len(fonts), 2)
        self.assertTrue(all(dict(s.files)["OFL.txt"] == OFL for s in fonts))

    def test_check_fails_when_a_new_crate_ships(self) -> None:
        self.generate()
        lock = LOCK.replace(' "itoa",\n]\n\n[[package]]\nname = "formportal-core"', ' "itoa",\n "unused",\n]\n\n[[package]]\nname = "formportal-core"')
        write(os.path.join(self.repo, "Cargo.lock"), lock)
        self.assertEqual(notices.check(self.repo), ["crate unused 0.1.0 ships but has no notice"])

    def test_check_fails_when_a_crate_is_dropped_or_bumped(self) -> None:
        self.generate()
        write(os.path.join(self.repo, "Cargo.lock"), LOCK.replace('version = "1.0.20"', 'version = "1.0.21"'))
        self.assertEqual(notices.check(self.repo), ["crate ryu 1.0.21 ships but has no notice",
                                                     "crate ryu 1.0.20 has a notice but no longer ships"])

    def test_check_fails_when_a_production_npm_package_is_added(self) -> None:
        self.generate()
        write(os.path.join(self.repo, "demo", "package-lock.json"), npm_lock({"node_modules/other": {"version": "1.0.0"}}))
        self.assertEqual(notices.check(self.repo), ["npm other 1.0.0 ships but has no notice"])

    def test_check_fails_when_a_font_or_its_licence_changes(self) -> None:
        self.generate()
        write(os.path.join(self.repo, "demo", "fonts", "OFL.txt"), OFL + "Reserved Font Name: Sample\n")
        problems = notices.check(self.repo)
        self.assertTrue(any(p.startswith("font demo/fonts ") and p.endswith("ships but has no notice") for p in problems), problems)
        self.assertIn("font demo/fonts: the licence text differs from the file beside the faces", problems)

    def test_check_fails_without_the_file(self) -> None:
        self.assertEqual(notices.check(self.repo), [f"{notices.OUT_NAME} is missing"])
        self.assertEqual(notices.main(["--check", "--repo", self.repo]), 1)


class RepositoryNoticesTest(unittest.TestCase):
    def test_the_committed_file_covers_what_ships(self) -> None:
        self.assertEqual(notices.check(notices.REPO), [])


if __name__ == "__main__":
    unittest.main()
