"""The runes of every Runeshape combination, and the project's verdict on each rune: extract, check, compare.

Developer-only, and offline: no command here sends a request. The expedition
helper names the rune a combination passes on from two data files:

    py -3 -m tools.expedition_helper.runes extract [--cache DIR] [--rewards FILE] [--price-ids FILE] [--out FILE]
    py -3 -m tools.expedition_helper.runes check [--data FILE] [--rewards FILE] [--ratings FILE]
    py -3 -m tools.expedition_helper.runes compare [--cache DIR] [--rewards FILE] [--price-ids FILE] [--data FILE]

`extract` writes `combinations.json` from the combinations page in the cache
that `tools.expedition_helper.rewards fetch` filled: per combination the
reward's name exactly as `rewards.json` has it, how many of it, and its runes
from the first tile to the last. The page's entries and the wording of a
reward come from `rewards.py`. The quantity is null for a reward taken to be
worded without one: gems, uniques, `Verisium Pile` and, by assumption, as
nobody has seen the row, `Random Currency`. A row of the game can lack the
quantity the file has: `Uncut Skill Gem`, 1 in the file, was seen without one.
A rune is named twice on the page, by the page its picture links and by the
picture's title, and the two must agree. The run stops, with nothing written,
on a reward `rewards.json` lacks, a rune that is not in `RUNES`, a combination
without runes, and two combinations of one reward and quantity.

`check` holds that file to the same rules, and `rune-ratings.json` to its own.
The ratings are written by hand and are the project's own judgement: one row
for each of the 34 runes, with a verdict, for `avoid_if` alone a condition and
its short form, and for every verdict but `none` a reason. The sources are the
player guides it is based on, each with its address, what it says in a few
words of ours and the day it was read. A guide of which only a search excerpt
was read is marked, and no verdict rests on such guides alone. A reason is the
app's own word, so it never names a guide.

`compare` extracts in memory and says how many combinations of the shipped
file are what the cached page says.

Both files keep names, numbers, addresses and dates, and in the ratings our
own words: no pictures, no text of the game and no sentence of a guide
(AGENTS.md § "Legal").
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import urllib.parse
from pathlib import Path

from tools.crafting_helper import poe2db
from tools.crafting_helper.poe2db import ExtractError, ToolError
from tools.expedition_helper import rewards

DEFAULT_DATA = rewards.DEFAULT_DATA.with_name("combinations.json")
DEFAULT_RATINGS = rewards.DEFAULT_DATA.with_name("rune-ratings.json")

SCHEMA = 1
SOURCE = poe2db.page_url(rewards.LIST_SLUG)
SOURCE_NOTE = (
    "The runes of every Runeshape combination, in order, from poe2db's Runeshape Combinations page (poe2db.tw; its "
    "wiki content is CC BY-NC-SA 3.0) as it was on the read date. A reward is named as in rewards.json. The quantity "
    "is null where a row is taken to show no number: gems, uniques and Verisium Pile, as rows seen in the game do, "
    "and Random Currency by assumption, as nobody has seen its row; if it shows a number, the app says Rune not "
    "read. A row of the game can lack the quantity given here, as Uncut Skill Gem was seen to. The "
    "names are poe2db's for the game's runes, by Grinding Gear Games."
)
FILE_KEYS = ["schema", "source_note", "source", "read", "combinations"]
COMBINATION_KEYS = ["reward", "quantity", "runes"]

# Every rune on poe2db's page of 2026-12-28, as it is named there, without the word `Rune` that ends each name.
# One that is not here stops `extract`: it needs a row in the ratings first.
RUNES = (
    "Adaptive", "Arcane", "Bait", "Bloodletting", "Bond", "Celestial", "Cold", "Cyclonic", "Death", "Earth",
    "Electrocuting", "Fire", "Life", "Lightning", "Momentum", "Moon", "Oath", "Opulent", "Power", "Prismatic",
    "Protective", "Rage", "Rebirth", "Sky", "Soul", "Stone", "Tempest", "Tidal", "Time", "Toxic", "Vision",
    "Volcanic", "Ward", "Wisdom",
)

RATINGS_KEYS = ["schema", "note", "runes"]
RATING_KEYS = ["rune", "verdict", "condition", "short_condition", "reason", "sources"]
RATING_SOURCE_KEYS = ["url", "says", "read", "excerpt_only"]
VERDICTS = ("take", "good", "avoid_if", "risky", "none")
# Guides that refused the fetch, so that only a search engine's excerpt of them was read. Take a host out
# once its page has been read.
EXCERPT_HOSTS = frozenset({"conquestcapped.com"})

# A tile's title is the rune, after the levels it is offered at when the page gives them.
_TITLE_RE = re.compile(r"^(?:Level \d+ - \d+ )?(\S.*) Rune$")


# --------------------------------------------------------------------------
# The combinations

def rune_names(combination: rewards.Combination) -> list[str]:
    """The combination's runes in order."""
    if not combination.tiles:
        raise ExtractError("%s: %r has no runes" % (rewards.LIST_SLUG, combination.text))
    names = []
    for href, title in combination.tiles:
        match = _TITLE_RE.match(title)
        name = match.group(1) if match else None
        if name not in RUNES:
            raise ExtractError("%s: %r has a tile titled %r, which is no rune this tool knows"
                               % (rewards.LIST_SLUG, combination.text, title))
        if href.removeprefix("/us/") != name + "_Rune":
            raise ExtractError("%s: %r has a tile titled %r that links %r"
                               % (rewards.LIST_SLUG, combination.text, title, href))
        names.append(name)
    return names


def reward_kinds(path: Path) -> dict[str, str]:
    """The kind of every reward by its name in `rewards.json`."""
    problems = rewards.check_file(path)
    if problems:
        raise ToolError("%s breaks its rules: %s" % (path, "; ".join(problems[:8])))
    return {row["name"]: row["kind"] for row in poe2db._read_data(path)[1]["rows"]}


def _sort_key(combination: dict) -> tuple:
    return combination["reward"].lower(), combination["reward"], combination["quantity"] or 0


def build(cache: Path, price_ids: Path, rewards_file: Path) -> dict:
    """combinations.json from the cached page."""
    kinds = reward_kinds(rewards_file)
    day, pairs, _ = rewards.rewarded(cache, rewards.known_ids(price_ids))
    found = [{"reward": row["name"], "quantity": rewards.quantity(combination, row), "runes": rune_names(combination)}
             for combination, row in pairs]
    data = {"schema": SCHEMA, "source_note": SOURCE_NOTE, "source": SOURCE, "read": day,
            "combinations": sorted(found, key=_sort_key)}
    problems = check_combinations(data, kinds)
    if problems:
        raise ExtractError("the combinations break the file rules, nothing written: " + "; ".join(problems[:8]))
    return data


# --------------------------------------------------------------------------
# The files' rules

def _is_line(value) -> bool:
    return isinstance(value, str) and value != "" and value == " ".join(value.split())


def _label(combination: dict) -> str:
    count = combination["quantity"]
    return combination["reward"] if count is None else "%sx %s" % (count, combination["reward"])


def _combination_problems(combination: dict, kinds: dict[str, str]) -> list[str]:
    reward, count, runes = (combination[key] for key in COMBINATION_KEYS)
    problems = []
    if reward not in kinds:
        problems.append("rewards.json has no such reward")
    elif kinds[reward] in rewards.WORDED_WITHOUT or reward in rewards.ALONE:
        if count is not None:
            problems.append("it has a quantity, and the game words it without one")
    elif type(count) is not int or count < 1:
        problems.append("the quantity %r is not a number of one or more" % (count,))
    if not isinstance(runes, list) or not runes:
        problems.append("it has no runes")
    else:
        problems.extend("%r is no rune this tool knows" % (rune,) for rune in runes if rune not in RUNES)
    return problems


def check_combinations(data, kinds: dict[str, str]) -> list[str]:
    """Every way the combinations break their rules; empty when they keep them."""
    if not isinstance(data, dict) or list(data) != FILE_KEYS:
        return ["keys are not %s" % FILE_KEYS]
    problems = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if data["source_note"] != SOURCE_NOTE:
        problems.append("source_note is not the one extract writes")
    if data["source"] != SOURCE:
        problems.append("the source %r is not %s" % (data["source"], SOURCE))
    if not poe2db._is_iso_date(data["read"]):
        problems.append("the read date %r is not an ISO date" % (data["read"],))
    rows = data["combinations"]
    if not isinstance(rows, list) or not rows:
        return problems + ["combinations is not a list of combinations"]
    if not all(isinstance(row, dict) and list(row) == COMBINATION_KEYS and isinstance(row["reward"], str)
               for row in rows):
        return problems + ["a combination's keys are not %s, or its reward is no name" % COMBINATION_KEYS]
    seen = set()
    for row in rows:
        problems.extend("%s: %s" % (_label(row), problem) for problem in _combination_problems(row, kinds))
        if _label(row) in seen:
            problems.append("%s is there twice, so a row of it could have either's runes" % _label(row))
        seen.add(_label(row))
    have = {row["reward"] for row in rows}
    problems.extend("%s is in rewards.json and has no combination" % name for name in kinds if name not in have)
    if not problems and rows != sorted(rows, key=_sort_key):
        problems.append("the combinations are not sorted by reward and quantity")
    return problems


def _guide_problems(guide) -> list[str]:
    if not isinstance(guide, dict) or list(guide) != RATING_SOURCE_KEYS:
        return ["a source's keys are not %s" % RATING_SOURCE_KEYS]
    problems = []
    url, says, read, excerpt_only = (guide[key] for key in RATING_SOURCE_KEYS)
    parts = urllib.parse.urlsplit(url) if isinstance(url, str) else None
    if parts is None or parts.scheme != "https" or not parts.netloc or not parts.path.strip("/"):
        problems.append("the source %r is not the address of a page" % (url,))
    elif excerpt_only is not (parts.netloc.removeprefix("www.") in EXCERPT_HOSTS):
        problems.append("the source %s: excerpt_only is %r, which is not how it was read" % (url, excerpt_only))
    if not _is_line(says):
        problems.append("the source %s: what it says is not one line of text" % (url,))
    if not poe2db._is_iso_date(read):
        problems.append("the source %s: the read date %r is not an ISO date" % (url, read))
    return problems


def _rating_problems(row: dict) -> list[str]:
    verdict, reason, sources = row["verdict"], row["reason"], row["sources"]
    if verdict not in VERDICTS:
        return ["the verdict %r is not one of %s" % (verdict, ", ".join(VERDICTS))]
    problems = []
    for key in ("condition", "short_condition"):
        if verdict == "avoid_if":
            if not _is_line(row[key]) or row[key] != row[key].lower():
                problems.append("avoid_if needs a %s, a few words in lower case" % key)
        elif row[key] is not None:
            problems.append("the verdict %s takes no %s" % (verdict, key))
    if not isinstance(sources, list):
        return problems + ["sources is not a list"]
    for guide in sources:
        problems.extend(_guide_problems(guide))
    if verdict == "none":
        if reason is not None:
            problems.append("a rune without a verdict takes no reason")
        return problems
    if not _is_line(reason) or not reason.endswith("."):
        problems.append("the verdict %s needs a reason, one line that ends in a full stop" % verdict)
    elif "guide" in reason.lower():
        problems.append("its reason names a guide, and the verdict is the app's own")
    if not sources:
        problems.append("the verdict %s needs a source" % verdict)
    elif not problems and all(guide["excerpt_only"] for guide in sources):
        problems.append("the verdict %s needs a source that was read itself, not only as a search excerpt" % verdict)
    return problems


def check_ratings(data) -> list[str]:
    """Every way the ratings break their rules; empty when they keep them."""
    if not isinstance(data, dict) or list(data) != RATINGS_KEYS:
        return ["keys are not %s" % RATINGS_KEYS]
    problems = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not _is_line(data["note"]):
        problems.append("note is not one line of text")
    rows = data["runes"]
    if not isinstance(rows, list) or not all(isinstance(row, dict) and list(row) == RATING_KEYS for row in rows):
        return problems + ["a rune's keys are not %s" % RATING_KEYS]
    names = [row["rune"] for row in rows]
    if names != list(RUNES):
        problems.extend("%s has no row" % name for name in RUNES if name not in names)
        problems.extend("%r is no rune this tool knows" % (name,) for name in names if name not in RUNES)
        problems.extend("%s has more than one row" % name for name in RUNES if names.count(name) > 1)
        if not problems:
            problems.append("the runes are not in order of name")
    for row in rows:
        problems.extend("%s: %s" % (row["rune"], problem) for problem in _rating_problems(row))
    return problems


def _file_problems(path: Path, rules) -> list[str]:
    if not path.is_file():
        return ["%s is missing" % path]
    try:
        text, data = poe2db._read_data(path)
    except (UnicodeDecodeError, ValueError) as err:
        return ["%s: %s" % (path, err)]
    problems = rules(data)
    if text != poe2db.dumps(data):
        problems.append("%s is not written as extract writes a file: two spaces a level, no escapes" % path.name)
    return problems


# --------------------------------------------------------------------------
# The commands

def extract(cache: Path, price_ids: Path | None = None, rewards_file: Path | None = None, out_file: Path | None = None,
            out=None) -> dict:
    """Write combinations.json from the cache. Returns the data as written."""
    out_file = Path(out_file or DEFAULT_DATA)
    data = build(cache, price_ids or rewards.DEFAULT_PRICE_IDS, rewards_file or rewards.DEFAULT_DATA)
    rewards.write_data(out_file, data)
    print("wrote %s: %d combinations, from the page of %s" % (out_file, len(data["combinations"]), data["read"]),
          file=out or sys.stdout)
    return data


def check(data_file: Path | None = None, rewards_file: Path | None = None, ratings_file: Path | None = None,
          out=None) -> list[str]:
    out = out or sys.stdout
    data_file, ratings_file = Path(data_file or DEFAULT_DATA), Path(ratings_file or DEFAULT_RATINGS)
    kinds = reward_kinds(rewards_file or rewards.DEFAULT_DATA)
    every = []
    for path, rules in ((data_file, lambda data: check_combinations(data, kinds)), (ratings_file, check_ratings)):
        problems = _file_problems(path, rules)
        for problem in problems:
            print(problem, file=out)
        print("%s: %s" % (path, "%d problem(s)" % len(problems) if problems else "clean"), file=out)
        every.extend(problems)
    return every


def compare(cache: Path, price_ids: Path | None = None, rewards_file: Path | None = None,
            data_file: Path | None = None, out=None) -> bool:
    """Whether the shipped file is what the cached page says; prints how many combinations agree."""
    out = out or sys.stdout
    data_file = Path(data_file or DEFAULT_DATA)
    rewards_file = rewards_file or rewards.DEFAULT_DATA
    kinds = reward_kinds(rewards_file)
    problems = _file_problems(data_file, lambda data: check_combinations(data, kinds))
    if problems:
        raise ToolError("%s breaks its rules: %s" % (data_file, "; ".join(problems[:8])))
    shipped = poe2db._read_data(data_file)[1]
    page = build(cache, price_ids or rewards.DEFAULT_PRICE_IDS, rewards_file)
    mine, theirs = ({_label(row): row["runes"] for row in data["combinations"]} for data in (shipped, page))
    labels = list(dict.fromkeys([*mine, *theirs]))
    differ = [label for label in labels if mine.get(label) != theirs.get(label)]
    for label in differ:
        print("%s: the file says %s, the page %s"
              % (label, *(", ".join(runes[label]) if label in runes else "nothing" for runes in (mine, theirs))),
              file=out)
    if shipped["read"] != page["read"]:
        print("the file is of the page of %s" % shipped["read"], file=out)
    print("%d of %d combinations agree with the cached page of %s"
          % (len(labels) - len(differ), len(labels), page["read"]), file=out)
    return shipped == page


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.expedition_helper.runes",
        description="Developer-only, offline: write the runes of every Runeshape combination from the cached poe2db "
                    "page, check that file and the hand-written rune ratings, and compare the file with the page.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{extract,check,compare}")
    e = sub.add_parser("extract", help="write combinations.json from the cached page")
    c = sub.add_parser("check", help="hold combinations.json and rune-ratings.json to their rules")
    m = sub.add_parser("compare", help="count the combinations that are what the cached page says")
    for p in (e, m):
        p.add_argument("--cache", type=Path, default=None,
                       help="the page cache of tools.expedition_helper.rewards "
                            "(default %%LOCALAPPDATA%%\\ExilePact2\\expedition-helper\\poe2db-cache)")
        p.add_argument("--price-ids", type=Path, default=rewards.DEFAULT_PRICE_IDS,
                       help="the crafting helper's id table (default apps/crafting-helper/data/price-ids.json)")
    for p in (e, c, m):
        p.add_argument("--rewards", type=Path, default=rewards.DEFAULT_DATA,
                       help="the reward table (default apps/expedition-helper/data/rewards.json)")
    e.add_argument("--out", type=Path, default=DEFAULT_DATA,
                   help="the file to write (default apps/expedition-helper/data/combinations.json)")
    for p in (c, m):
        p.add_argument("--data", type=Path, default=DEFAULT_DATA,
                       help="the combinations (default apps/expedition-helper/data/combinations.json)")
    c.add_argument("--ratings", type=Path, default=DEFAULT_RATINGS,
                   help="the ratings (default apps/expedition-helper/data/rune-ratings.json)")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.command == "check":
            return 1 if check(args.data, args.rewards, args.ratings) else 0
        cache = args.cache if args.cache is not None else rewards.default_cache_dir()
        if args.command == "extract":
            extract(cache, args.price_ids, args.rewards, args.out)
            return 0
        return 0 if compare(cache, args.price_ids, args.rewards, args.data) else 1
    except (ToolError, OSError, KeyError, json.JSONDecodeError) as err:
        print("runes: error: %s" % err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
