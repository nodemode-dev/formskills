import json
import os
import shutil
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
SETUP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SETUP)

import notices  # noqa: E402
import notices_crates  # noqa: E402

REPO = os.path.dirname(SETUP)
LOCK = """version = 4

[[package]]
name = "formskills"
version = "1.0.0"
dependencies = ["formskills-core", "tauri"]

[[package]]
name = "formskills-core"
version = "1.0.0"
dependencies = ["serde 1.0.0"]

[[package]]
name = "formskills-cli"
version = "1.0.0"
dependencies = ["clap"]

[[package]]
name = "serde"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "tauri"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = ["serde 1.0.0"]

[[package]]
name = "clap"
version = "4.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"""
VITE_LICENCE = "# Vite core license\nMIT License\n\nCopyright (c) Vite contributors\n\n# Licenses of bundled dependencies\nother text\n"


def tree() -> str:
    root = tempfile.mkdtemp(prefix="formskills-notices-")
    os.makedirs(os.path.join(root, "frontend", "node_modules", "vite"))
    with open(os.path.join(root, "Cargo.lock"), "w", encoding="utf-8") as handle:
        handle.write(LOCK)
    lock = {"packages": {"": {"name": "formskills"},
                         "node_modules/vite": {"version": "8.0.0", "license": "MIT", "dev": True},
                         "node_modules/typescript": {"version": "7.0.0", "license": "Apache-2.0", "dev": True}}}
    with open(os.path.join(root, "frontend", "package-lock.json"), "w", encoding="utf-8") as handle:
        json.dump(lock, handle)
    with open(os.path.join(root, "frontend", "node_modules", "vite", "LICENSE.md"), "w", encoding="utf-8") as handle:
        handle.write(VITE_LICENCE)
    return root


def write_notices(root: str, sections) -> None:
    with open(os.path.join(root, notices.OUT_NAME), "w", encoding="utf-8") as handle:
        handle.write(notices.render(sections))


def crate(name: str, version: str, note: str = "", files=None) -> "notices.Section":
    return notices.Section("crate", name, version, "MIT", "https://crates.io", files or [], note)


class NoticesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.root = tree()

    def tearDown(self) -> None:
        shutil.rmtree(self.root)

    def test_the_committed_notices_cover_what_ships(self) -> None:
        self.assertEqual(notices.check(REPO), [])

    def test_only_crates_the_app_reaches_are_listed(self) -> None:
        self.assertEqual(notices_crates.locked_crates(self.root), [("serde", "1.0.0"), ("tauri", "2.0.0")])

    def test_the_build_helper_is_listed_with_its_own_licence_only(self) -> None:
        sections = notices.npm_sections(self.root)
        self.assertEqual([(s.name, s.version) for s in sections], [("vite", "8.0.0")])
        self.assertEqual(sections[0].files, [("LICENSE.md", "# Vite core license\nMIT License\n\nCopyright (c) Vite contributors\n")])
        self.assertIn("build tool", sections[0].note)

    def test_render_and_parse_round_trip_with_shared_texts(self) -> None:
        text = "MIT text\n"
        sections = [crate("serde", "1.0.0", files=[("LICENSE", text)]), crate("tauri", "2.0.0", files=[("LICENSE-MIT", text)])]
        rendered = notices.render(sections)
        self.assertEqual(rendered.count("MIT text"), 1)
        parsed = notices.parse(rendered)
        self.assertEqual([(s.name, s.files) for s in parsed], [("serde", [("LICENSE", text)]), ("tauri", [("LICENSE-MIT", text)])])

    def test_check_passes_on_a_complete_file(self) -> None:
        write_notices(self.root, [*notices.npm_sections(self.root), crate("serde", "1.0.0", files=[("LICENSE", "x\n")]),
                                  crate("tauri", "2.0.0", note="no file")])
        self.assertEqual(notices.check(self.root), [])

    def test_check_names_a_missing_a_stale_and_an_empty_section(self) -> None:
        write_notices(self.root, [*notices.npm_sections(self.root), crate("serde", "0.9.0", files=[("LICENSE", "x\n")]),
                                  crate("tauri", "2.0.0")])
        self.assertEqual(notices.check(self.root), [
            "crate serde 1.0.0 ships but has no notice",
            "crate serde 0.9.0 has a notice but no longer ships",
            "crate tauri 2.0.0 has neither a licence text nor a note saying why",
        ])

    def test_check_fails_when_the_file_is_missing(self) -> None:
        self.assertEqual(notices.check(self.root), [f"{notices.OUT_NAME} is missing"])

    def test_a_crate_with_no_licence_file_says_so(self) -> None:
        folder = os.path.join(self.root, "serde-1.0.0")
        os.makedirs(folder)
        info = notices_crates.describe(("serde", "1.0.0"), {("serde", "1.0.0"): {"license": "MIT", "repository": "https://example.org/serde",
                                                                                   "manifest_path": os.path.join(folder, "Cargo.toml")}})
        self.assertEqual((info["licence"], info["source"], info["files"], info["state"]), ("MIT", "https://example.org/serde", [], "no-files"))

    def test_a_crate_with_no_licence_file_takes_the_vendored_texts(self) -> None:
        folder, vendored = os.path.join(self.root, "serde-1.0.0"), os.path.join(self.root, "texts")
        os.makedirs(folder)
        os.makedirs(os.path.join(vendored, "serde-1.0.0"))
        record = ("Upstream licence files for this package, fetched from its source repository.\n"
                  "Repository: https://example.org/serde\nRef: abc123\nFiles:\n"
                  "  LICENSE-MIT: https://example.org/serde/blob/abc123/LICENSE-MIT\n")
        for name, body in (("LICENSE-MIT", "MIT text\n"), ("SOURCE.txt", record)):
            with open(os.path.join(vendored, "serde-1.0.0", name), "w", encoding="utf-8") as handle:
                handle.write(body)
        info = notices_crates.describe(("serde", "1.0.0"), {("serde", "1.0.0"): {"license": "MIT", "manifest_path": os.path.join(folder, "Cargo.toml")}},
                                       vendored)
        self.assertEqual(info["state"], "vendored")
        self.assertEqual(info["files"], [("LICENSE-MIT", "MIT text\n"), ("SOURCE.txt", record)])
        self.assertEqual(info["provenance"], "upstream LICENSE-MIT: https://example.org/serde/blob/abc123/LICENSE-MIT")

    def test_a_reconstructed_text_names_the_spdx_source(self) -> None:
        record = ("reconstructed from SPDX MPL-2.0, holders from authors in the crate's Cargo.toml\n\n"
                  "Standard text: spdx/license-list-data v3.29.0\n"
                  "  LICENSE: https://github.com/spdx/license-list-data/blob/v3.29.0/text/MPL-2.0.txt\n")
        self.assertEqual(notices_crates.provenance(record),
                         "reconstructed from SPDX MPL-2.0, holders from authors in the crate's Cargo.toml "
                         "(spdx/license-list-data v3.29.0: https://github.com/spdx/license-list-data/blob/v3.29.0/text/MPL-2.0.txt)")

    def test_every_vendored_folder_records_its_source_and_is_used(self) -> None:
        shipped = {f"{n}-{v}" for n, v in notices_crates.locked_crates(REPO)}
        for name in os.listdir(notices_crates.VENDORED):
            folder = os.path.join(notices_crates.VENDORED, name)
            self.assertTrue(os.path.isfile(os.path.join(folder, notices_crates.SOURCE_FILE)), name)
            self.assertIn(name, shipped)


if __name__ == "__main__":
    unittest.main()
