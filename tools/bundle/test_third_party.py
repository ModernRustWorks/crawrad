#!/usr/bin/env python3
"""Unit tests for tools/bundle/third_party.py."""

from __future__ import annotations

import unittest
from third_party import external_packages


def _pkg(name: str) -> dict:
    return {"id": name, "name": name, "version": "1.0.0"}


def _node(name: str, deps: list[tuple[str, str | None]]) -> dict:
    """A resolve node. Each dep is (package, kind), kind None meaning normal."""
    return {
        "id": name,
        "deps": [{"pkg": pkg, "dep_kinds": [{"kind": kind}]} for pkg, kind in deps],
    }


class TestExternalPackages(unittest.TestCase):
    """What the third-party notice must and must not declare.

    The notice says which packages the product SHIPS. `cargo metadata` resolves
    dev-dependencies too, so taking every resolved node over-declared -- and a
    licence we never distribute could stop the release outright, which is what
    happened on the v0.1.2 tag: `slint-interpreter`, a dev-dependency used to
    compile generated markup in a test, reaches `i-slint-backend-qt`, whose
    licence has no notice text to render.
    """

    def _meta(self, nodes: list[dict]) -> dict:
        return {
            "workspace_members": ["ours"],
            "packages": [_pkg(n["id"]) for n in nodes],
            "resolve": {"nodes": nodes},
        }

    def test_normal_dependency_is_declared(self) -> None:
        meta = self._meta([_node("ours", [("shipped", None)]), _node("shipped", [])])
        self.assertEqual([p["name"] for p in external_packages(meta)], ["shipped"])

    def test_build_dependency_is_declared(self) -> None:
        # A build script can generate code that lands in the binary, so a build
        # edge is declared. Over-declaring is the safe direction for a notice.
        meta = self._meta([_node("ours", [("gen", "build")]), _node("gen", [])])
        self.assertEqual([p["name"] for p in external_packages(meta)], ["gen"])

    def test_dev_dependency_is_not_declared(self) -> None:
        meta = self._meta([_node("ours", [("harness", "dev")]), _node("harness", [])])
        self.assertEqual(external_packages(meta), [])

    def test_whole_chain_below_a_dev_dependency_is_not_declared(self) -> None:
        # This is the v0.1.2 release failure in miniature: the GPL-licensed crate
        # is three edges below a test-only one, and no edge to it is normal.
        meta = self._meta(
            [
                _node("ours", [("interpreter", "dev")]),
                _node("interpreter", [("selector", None)]),
                _node("selector", [("qt-backend", None)]),
                _node("qt-backend", []),
            ]
        )
        self.assertEqual(external_packages(meta), [])

    def test_a_package_reached_both_ways_is_declared(self) -> None:
        # The rule drops a package only when EVERY edge reaching it is a dev
        # edge. Failing to declare something we DO ship is worse than declaring
        # too much, so a shared package stays.
        meta = self._meta(
            [
                _node("ours", [("harness", "dev"), ("shipped", None)]),
                _node("harness", [("shared", None)]),
                _node("shipped", [("shared", None)]),
                _node("shared", []),
            ]
        )
        self.assertEqual(
            [p["name"] for p in external_packages(meta)], ["shared", "shipped"]
        )

    def test_workspace_members_are_never_declared(self) -> None:
        # Our own crates are the product, not third parties, even when one
        # depends on another.
        meta = {
            "workspace_members": ["ours", "also-ours"],
            "packages": [_pkg("ours"), _pkg("also-ours"), _pkg("shipped")],
            "resolve": {
                "nodes": [
                    _node("ours", [("also-ours", None)]),
                    _node("also-ours", [("shipped", None)]),
                    _node("shipped", []),
                ]
            },
        }
        self.assertEqual([p["name"] for p in external_packages(meta)], ["shipped"])

    def test_a_dep_with_no_kinds_counts_as_normal(self) -> None:
        # Older `cargo metadata` output omits `dep_kinds`. Treating that as
        # normal keeps the notice over-declaring rather than under-declaring.
        meta = {
            "workspace_members": ["ours"],
            "packages": [_pkg("ours"), _pkg("shipped")],
            "resolve": {
                "nodes": [
                    {"id": "ours", "deps": [{"pkg": "shipped"}]},
                    {"id": "shipped", "deps": []},
                ]
            },
        }
        self.assertEqual([p["name"] for p in external_packages(meta)], ["shipped"])


if __name__ == "__main__":
    unittest.main()
