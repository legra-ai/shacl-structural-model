"""Check public guide discovery, package coverage, and generated site links."""

import argparse
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import tomllib
import unittest
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://legra-ai.github.io/shacl-structural-model/"
GUIDES = {
    "getting-started": "Getting started",
    "shapes-and-constraints": "Shapes and constraints",
    "values-and-identity": "Values and identity",
    "node-expressions": "Node expressions",
    "sparql-and-af": "SPARQL and Advanced Features",
    "inference-rules": "Inference rule declarations",
    "annotations-and-graphs": "Annotations and graphs",
    "serialization-and-integration": "Serialization and integration",
    "development": "Development and verification",
    "specification-coverage": "Specification coverage",
}
SITE = None


class Html(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.links = []
        self.ids = set()
        self.feed(text)

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.add(attrs["id"])
        if tag == "a" and "href" in attrs:
            self.links.append(attrs["href"])


class GuideSources(unittest.TestCase):
    def test_public_guides_have_stable_routes_and_home_links(self):
        readme = (ROOT / "README.md").read_text()
        orders = set()
        for slug, title in GUIDES.items():
            with self.subTest(guide=slug):
                text = (ROOT / "docs" / "guides" / f"{slug}.md").read_text()
                self.assertTrue(text.startswith("---\n"))
                self.assertIn(f"title: {title}\n", text)
                self.assertIn(f"permalink: /{slug}/\n", text)
                self.assertIn(f"subject: urn:shacl-structural-model:guide:{slug}\n", text)
                order = int(re.search(r"(?m)^nav_order: (\d+)$", text)[1])
                self.assertNotIn(order, orders)
                orders.add(order)
                self.assertIn(BASE + slug + "/", readme)

    def test_public_docs_describe_current_alpha_without_migration_sections(self):
        paths = [ROOT / "README.md", *(ROOT / "docs" / "guides").glob("*.md")]
        for path in paths:
            with self.subTest(page=path.name):
                self.assertNotRegex(path.read_text(), r"(?im)^#{1,6}\s+Migrat(?:ing|ion)\b")

    def test_guides_ship_and_their_rust_examples_remain_doctests(self):
        include = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["include"]
        self.assertIn("docs/guides/*.md", include)
        harness = (ROOT / "src" / "documentation_tests.rs").read_text()
        lib = (ROOT / "src" / "lib.rs").read_text()
        self.assertIn("#[cfg(doctest)]\nmod documentation_tests;", lib)
        for slug in GUIDES:
            text = (ROOT / "docs" / "guides" / f"{slug}.md").read_text()
            if "```rust" in text:
                self.assertIn(f'include_str!("../docs/guides/{slug}.md")', harness)

    def test_operational_and_historical_notes_are_not_public_content(self):
        ignored = (ROOT / ".grapharchignore").read_text().splitlines()
        self.assertIn("AGENT-*.md", ignored)
        self.assertIn("docs/decisions/", ignored)


@unittest.skipUnless(SITE is not None, "pass --site to check a generated GraphArch build")
class GeneratedGuides(unittest.TestCase):
    def test_guides_are_searchable_and_home_links_resolve_to_them(self):
        index = json.loads((SITE / "search-index.json").read_text())
        routes = {entry["route"]: entry for entry in index}
        home = Html((SITE / "index.html").read_text())
        for slug, title in GUIDES.items():
            with self.subTest(guide=slug):
                self.assertTrue((SITE / slug / "index.html").is_file())
                self.assertIn(slug + "/", routes)
                self.assertEqual(routes[slug + "/"]["title"], title)
                self.assertIn(BASE + slug + "/", home.links)
        self.assertFalse(any("AGENT-MEMORY" in entry["route"] for entry in index))
        self.assertFalse(any("docs/decisions/" in entry["route"] for entry in index))

    def test_every_local_html_link_and_fragment_resolves(self):
        pages = {path.resolve(): Html(path.read_text()) for path in SITE.rglob("*.html")}
        for source, html in pages.items():
            for href in html.links:
                target = urlsplit(href)
                if target.scheme or target.netloc:
                    continue
                path = unquote(target.path)
                resolved = (SITE / path.lstrip("/") if path.startswith("/") else source.parent / path).resolve() if path else source
                if resolved.is_dir():
                    resolved /= "index.html"
                with self.subTest(page=str(source.relative_to(SITE)), link=href):
                    self.assertTrue(resolved.is_relative_to(SITE), "link escapes site")
                    self.assertTrue(resolved.exists(), "missing local link target")
                    if target.fragment and resolved in pages:
                        self.assertIn(unquote(target.fragment), pages[resolved].ids)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--site", type=Path)
    options, remainder = parser.parse_known_args()
    if options.site:
        SITE = options.site.resolve(strict=True)
        # The decorator runs before argument parsing; enable the site cases here.
        GeneratedGuides.__unittest_skip__ = False
    unittest.main(argv=[__file__, *remainder])
