#!/usr/bin/env python3
"""Copy SilkCircuit's palette into the builtin SilkCircuit themes.

The `[palette]` entries in src/builtins/silkcircuit_*.toml keep the names and
colors of the latest SilkCircuit release. Run this to update the colors, or
with --check to fail when they differ.
"""

import json
import re
import sys
from pathlib import Path
from urllib.request import urlopen

REPO = "hyperb1iss/silkcircuit"
BUILTINS = Path(__file__).parent.parent / "src" / "builtins"
ENTRY = re.compile(r'^(\w+)( *= *")(#[0-9a-fA-F]{6})(")', re.MULTILINE)


def latest_release() -> str:
    """The newest tag, read from where GitHub redirects the latest release."""
    with urlopen(f"https://github.com/{REPO}/releases/latest", timeout=30) as page:
        return page.url.rsplit("/", 1)[-1]


def upstream_colors(tag: str, variant: str) -> dict[str, str]:
    url = f"https://raw.githubusercontent.com/{REPO}/{tag}/palette/silkcircuit-{variant}.json"
    with urlopen(url, timeout=30) as page:
        return {name: color["hex"] for name, color in json.load(page)["colors"].items()}


def sync(text: str, colors: dict[str, str]) -> tuple[str, list[str], list[str]]:
    """The updated theme file, what changed, and the names SilkCircuit no longer has."""
    before, header, rest = text.partition("[palette]\n")
    palette, tokens, after = rest.partition("[tokens]\n")
    if not (header and tokens and ENTRY.search(palette)):
        raise SystemExit("expected a [palette] of hex colors followed by [tokens]")

    changed, unknown = [], []

    def replace(entry: re.Match[str]) -> str:
        name, equals, old, quote = entry.groups()
        new = colors.get(name)
        if new is None:
            unknown.append(name)
        elif new.lower() != old.lower():
            changed.append(f"{name} {old} -> {new}")
            return f"{name}{equals}{new}{quote}"
        return entry[0]

    palette = ENTRY.sub(replace, palette)
    return before + header + palette + tokens + after, changed, unknown


def main() -> int:
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] and not check:
        raise SystemExit(__doc__)

    themes = sorted(BUILTINS.glob("silkcircuit_*.toml"))
    if not themes:
        raise SystemExit(f"no SilkCircuit themes in {BUILTINS}")

    tag = latest_release()
    any_changed = any_unknown = False
    for path in themes:
        variant = path.stem.removeprefix("silkcircuit_")
        text, changed, unknown = sync(path.read_text(), upstream_colors(tag, variant))
        for line in changed:
            print(f"{path.name}: {line}")
        for name in unknown:
            print(f"{path.name}: SilkCircuit has no color named {name}")
        if changed and not check:
            path.write_text(text)
        any_changed |= bool(changed)
        any_unknown |= bool(unknown)

    if any_unknown:
        print("Rename or replace the unknown colors by hand.")
        return 1
    if any_changed and check:
        print(f"Run `just silkcircuit` to match SilkCircuit {tag}.")
        return 1
    print(
        f"{len(themes)} themes {'updated to' if any_changed else 'match'} SilkCircuit {tag}."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
