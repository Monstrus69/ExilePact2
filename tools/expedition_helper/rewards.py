"""Every Runeshape reward's name, kind and exchange id: fetch, extract, check, coverage.

Developer-only. The expedition helper reads a reward's name off the screen
and needs the id GGG's Currency Exchange feed knows it by. This tool writes
the table between the two and ships it as data:

    py -3 -m tools.expedition_helper.rewards fetch [--cache DIR] [--delay S] [--max-age DAYS]
    py -3 -m tools.expedition_helper.rewards extract --market FILE [--cache DIR] [--out FILE]
    py -3 -m tools.expedition_helper.rewards check [--data FILE]
    py -3 -m tools.expedition_helper.rewards coverage --market FILE [--league NAME] [--data FILE]

`fetch` asks poe2db.tw for its Runeshape Combinations page and for the page of
every item that page links, with the crafting helper's session
(`tools/crafting_helper/poe2db.py`): robots.txt first, one request at a time,
at least `--delay` seconds apart (default 3, never under 2, raised to
robots.txt's `Crawl-delay` when that is longer). The combinations page is
asked again once it is `--max-age` days old (default 7). An item page is asked
for once, and never when the crafting helper's `price-ids.json` already has an
id read from it. A page that answers HTTP 404 is recorded as that; any other
answer but 200 stops the run and leaves the cache as it was. The cache, by
default `%LOCALAPPDATA%\\ExilePact2\\expedition-helper\\poe2db-cache\\`, is
refused inside a git checkout, because raw pages are never tracked.

`extract` works offline and writes one row per distinct reward: the same
reward in another quantity is the same row. A name is worded as the game's
own row templates word it, without the quantity: an item by its name, a gem
as `Skill: <name>`, `Skill Level <n>: <name>` or `Support: <name>`. An item's
id is read from the part of its page that names it as `BaseType`, never from
the part the page happens to open on. `--market` names a saved answer of the
feed: a gem or a quest item gets no id and a reason that says its own id was
not in that hour of GGG's data, so the run stops when the hour does list one.
The ids are compared by their last part, without the folder before it: the
feed keeps gems under two folders. A quest item whose page gave no id was
looked for nowhere, so its reason is the page's. The run also stops, with
nothing written, on a reward without a link it does not know, a page that was
not fetched, and a table that breaks a rule of `check`.

`check` holds the file to its rules: no name twice (compared as the app
compares names, without case and marks), a known kind, an id or a reason on
every row, an id on items only and none under two names, no id on an uncut
gem that names no level, an id that ends in the level its name gives, a
poe2db address and an ISO date, and an id for each of the three currencies the
feed quotes prices in.

`coverage` counts, per kind, how many rewards have an id, how many of those
are a market key in one league of a saved answer, and how many were in a
market that traded there (units on both sides). The app prices an item from
its trades against the three quote currencies, so a reward that traded only
against something else is named: it has trades and no price.

The file keeps names, identifiers, addresses and dates, and nothing else of a
page: no pictures, no prices (AGENTS.md § "Legal"). The runes of each
combination are a file of their own, which `runes.py` writes from the same
page, by the names made here.
"""
from __future__ import annotations

import argparse
import datetime as _dt
import json
import os
import re
import sys
import urllib.parse
from collections import namedtuple
from pathlib import Path

from tools.crafting_helper import poe2db, price_feed
from tools.crafting_helper.poe2db import ExtractError, Session, ToolError
from tools.crafting_helper.price_ids import ID_PREFIX, _file_name, _have
from tools.quest_tracker.poe2db import SystemClock, parse_html, refuse_inside_git, urllib_fetcher

_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_DATA = _ROOT / "apps" / "expedition-helper" / "data" / "rewards.json"
DEFAULT_PRICE_IDS = _ROOT / "apps" / "crafting-helper" / "data" / "price-ids.json"
DEFAULT_LEAGUE = "Conquerors of Wraeclast"

LIST_SLUG = "Runeshape_Combinations"
# The tab that holds every combination, and the tabs that hold each once more by kind.
ALL_TAB = "RuneshapeCombinations"
UNIQUE_TAB = "Uniques"
KIND_TABS = ("Alloys", "Currency", "Gems", "Runes", UNIQUE_TAB)

SCHEMA = 1
SOURCE_NOTE = (
    "Runeshape rewards from poe2db (poe2db.tw; its wiki content is CC BY-NC-SA 3.0): each name from its Runeshape "
    "Combinations page, worded as the game's row templates word it and without the quantity, and each id from the "
    "item's own page on the row's read date. An id is the game's identifier for the item, by Grinding Gear Games. "
    "A reward without an id says why."
)
FILE_KEYS = ["schema", "source_note", "rows"]
ROW_KEYS = ["name", "kind", "base_item", "source", "read"]

# `item` is a named item the exchange may list: orbs, alloys, fluxes, runes, sagas, uncut gems.
ITEM, GEM, UNIQUE, RANDOM, QUEST = KINDS = ("item", "gem", "unique", "random", "quest")
REQUIRED = ("Exalted Orb", "Chaos Orb", "Divine Orb")

WHY_NO_LEVEL = "an uncut gem that names no level; every level has an id of its own"
WHY_NO_PAGE = "poe2db's combinations page links no item for it, so no id was read"
WHY_UNIQUE = "a kind of unique item, not one item"
WHY_RANDOM = "a random reward, not one item"
WHY_NOT_IN_HOUR = "%s; its own item id was not in the hour of GGG's data that was read"
WHY_404 = "its poe2db page answered HTTP 404"

# The rewards poe2db links no page for, outside its Uniques tab. One that is not here stops `extract`,
# so a new reward is looked at by a person before it gets a kind.
UNLINKED = {
    "Krillson's Bay Key": (ITEM, WHY_NO_PAGE),
    "Verisium Pile": (ITEM, WHY_NO_PAGE),
    "Random Currency": (RANDOM, WHY_RANDOM),
    "Uncut Skill Gem": (ITEM, WHY_NO_LEVEL),
    "Uncut Spirit Gem": (ITEM, WHY_NO_LEVEL),
    "Uncut Support Gem": (ITEM, WHY_NO_LEVEL),
}
# The rewards taken to be worded without a quantity: these kinds (a rule of the app too, `eh-core`'s `row.rs`,
# seen in screenshots for gems and in one session's log for uniques), and one item, seen in screenshots.
# For `Random Currency` it is the app's assumption: nobody has seen the row, and poe2db writes `5x`. If it is
# wrong, a row that shows a number says `Rune not read`. `Uncut Skill Gem` was seen without one too (2026-12-30) and
# is not here: it keeps its 1, and the app finds the one combination of a row without a quantity by itself.
WORDED_WITHOUT = frozenset({GEM, UNIQUE, RANDOM})
ALONE = frozenset({"Verisium Pile"})
# Items poe2db writes a level beside although the item has none; the level is dropped.
STRAY_LEVEL = frozenset({"Greater Exalted Orb"})

# The class poe2db gives the link of an item, and the `Class` row of the item's page.
LINK_KINDS = {"gemitem": GEM, "questitem": QUEST, "item_currency": ITEM, "whiteitem": ITEM}
SUPPORT_CLASS = "Support Gems"
CLASS_KINDS = {"Skill Gems": GEM, "Meta Skill Gem": GEM, SUPPORT_CLASS: GEM, "Quest Items": QUEST}

_SLUG_RE = re.compile(r"^(?:/us/)?([A-Za-z0-9_%'().,!~*-]+)$")
_AFTER_RE = re.compile(r"^(?:\(Level (\d+)\))?\s*(?:x(\d+))?$")
_QUANTITY_RE = re.compile(r"^\d+\s*x\s+|\s+x\s*\d+$", re.IGNORECASE)
_UNCUT_RE = re.compile(r"^Uncut (?:Skill|Spirit|Support) Gem$")
_LEVEL_RE = re.compile(r"\(Level (\d+)\)$")
_LAST_NUMBER_RE = re.compile(r"(\d+)$")

# One combination of the list page: its whole text, the kind tab it stands in, and, when it links an
# item, the link's text, page and class and the text after the link. `tiles` are its runes in order, each
# as the page its picture links and the picture's title; only `runes.py` reads them.
Combination = namedtuple("Combination", "text tab item slug css after tiles")
OwnItem = namedtuple("OwnItem", "id item_class")


def default_cache_dir() -> Path:
    base = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(base) / "ExilePact2" / "expedition-helper" / "poe2db-cache"


# --------------------------------------------------------------------------
# The combinations page

def _entries(tab) -> list:
    """(the element that names the reward, the combination's tiles), for every combination of one tab."""
    found = []
    for box in tab.find_all(cls="flex-grow-1"):
        head = box.find(cls="justify-content-between")
        span = head.find("span") if head is not None else None
        if span is None or not span.text():
            raise ExtractError("%s: a combination of tab %s names no reward" % (LIST_SLUG, tab.attrs.get("id")))
        named = {id(a) for a in head.find_all("a")}
        tiles = []
        for a in box.find_all("a"):
            if id(a) not in named:
                picture = a.find("img")
                title = "" if picture is None else picture.attrs.get("data-bs-title", "")
                tiles.append((a.attrs.get("href", ""), title.strip()))
        found.append((span, tuple(tiles)))
    return found


def _combination(span, tiles: tuple, tab: str) -> Combination:
    text = " ".join(span.text().split())
    links = [a for a in span.find_all("a") if a.text()]
    if not links:
        return Combination(text, tab, None, None, None, None, tiles)
    item = " ".join(links[0].text().split())
    if len(links) > 1 or not text.startswith(item):
        raise ExtractError("%s: %r does not start with its one item link" % (LIST_SLUG, text))
    href = links[0].attrs.get("href", "")
    match = _SLUG_RE.match(href)
    if not match or match.group(1).strip(".") == "":
        raise ExtractError("%s: %r links %r, which is not one page of the site" % (LIST_SLUG, text, href))
    return Combination(text, tab, item, match.group(1), links[0].attrs.get("class", ""), text[len(item):].strip(),
                       tiles)


def parse_list(html: str) -> list[Combination]:
    """Every combination by kind tab; the kind tabs must together repeat the tab that holds them all."""
    root = parse_html(html)
    tabs = {tab.attrs.get("id"): tab for tab in root.find_all(cls="tab-pane")}
    missing = [name for name in (ALL_TAB,) + KIND_TABS if name not in tabs]
    if missing:
        raise ExtractError("%s: no tab %s" % (LIST_SLUG, ", ".join(missing)))
    found = [_combination(span, tiles, name) for name in KIND_TABS for span, tiles in _entries(tabs[name])]
    every = sorted(" ".join(span.text().split()) for span, _ in _entries(tabs[ALL_TAB]))
    if not found or every != sorted(c.text for c in found):
        raise ExtractError("%s: the tabs %s and the tab %s do not hold the same combinations"
                           % (LIST_SLUG, ", ".join(KIND_TABS), ALL_TAB))
    return found


def known_ids(path: Path) -> dict[str, tuple[str, str]]:
    """(base item id, read date) by item page address, for every id the crafting helper's table has."""
    _, data = poe2db._read_data(path)
    return {row["source"]: (row["base_item"], row["read"]) for row in data["rows"] if row["base_item"] is not None}


# --------------------------------------------------------------------------
# Fetch

def fetch(cache: Path, price_ids: Path | None = None, delay: float = poe2db.DEFAULT_DELAY,
          max_age: int = poe2db.DEFAULT_MAX_AGE, fetcher=None, clock=None, out=None) -> list[str]:
    """Fetch robots.txt, a stale combinations page and every item page nothing answers for; the pages asked."""
    out = out or sys.stdout
    if not delay >= poe2db.MIN_DELAY:
        raise ToolError("refusing --delay %s: the minimum is %s seconds between requests" % (delay, poe2db.MIN_DELAY))
    if max_age < 0:
        raise ToolError("--max-age cannot be negative")
    cache = Path(cache)
    refuse_inside_git(cache, "rewards cache")
    clock = clock or SystemClock()
    today = clock.today()
    known = known_ids(price_ids or DEFAULT_PRICE_IDS)
    index = poe2db._load_index(cache)
    session = Session(fetcher or urllib_fetcher, clock, float(delay))
    robots = None
    asked: list[str] = []

    def ask(slugs: list[str], absent_is_an_answer: bool) -> None:
        nonlocal robots
        if robots is None:
            robots = poe2db._load_robots(session)
            session.delay = max(session.delay, robots.crawl_delay() or 0)
        refused = [slug for slug in slugs if not robots.allows(poe2db.page_url(slug))]
        if refused:
            raise ToolError("robots.txt disallows %s; none of these pages was asked for" % ", ".join(refused))
        for slug in slugs:
            url = poe2db.page_url(slug)
            status, body = session.get(url)
            if status != 200 and not (status == 404 and absent_is_an_answer):
                raise ToolError("%s answered HTTP %s; its cache entry is unchanged (%d page(s) fetched before it)"
                                % (url, status, len(asked)))
            cache.mkdir(parents=True, exist_ok=True)
            record = {"slug": slug, "url": url, "fetched": today.isoformat(), "status": status}
            if status == 200:
                record["file"] = _file_name(slug)
                (cache / record["file"]).write_bytes(body)
            index["pages"][slug] = record
            poe2db._save_index(cache, index)
            asked.append(slug)
            print("fetch %s: %s" % (slug, "%d bytes" % len(body) if status == 200 else "HTTP 404, recorded"), file=out)

    if not poe2db._fresh(index["pages"].get(LIST_SLUG), cache, today, max_age):
        ask([LIST_SLUG], absent_is_an_answer=False)
    slugs: list[str] = []
    for combination in parse_list(poe2db._cached(cache, index["pages"][LIST_SLUG])):
        slug = combination.slug
        if slug is not None and slug not in slugs and poe2db.page_url(slug) not in known:
            slugs.append(slug)
    missing = [slug for slug in slugs if not _have(index["pages"].get(slug), cache)]
    if missing:
        ask(missing, absent_is_an_answer=True)
    if asked:
        print("fetched %d page(s); cache %s" % (len(asked), cache), file=out)
    else:
        print("the combinations page and all %d item pages are in the cache; nothing asked" % len(slugs), file=out)
    return asked


# --------------------------------------------------------------------------
# Reading one item page

def own_items(html: str, name: str) -> tuple[set[OwnItem], str | None]:
    """(every item the page describes under `name`, why it is not exactly one).

    A page keeps each item it shows in a tab, and opens on another thing than the item often enough (a
    passive of the same name) that the open tab identifies nothing. The `BaseType` row does. Four gems share
    their page and name with the gem an ascendancy grants, so one name can have two ids.
    """
    root = parse_html(html)
    named, found = False, set()
    for scope in list(root.find_all(cls="tab-pane")) or [root]:
        fields: dict[str, set[str]] = {}
        for card in scope.find_all(cls="name-value"):
            key, value = card.find(cls="name"), card.find(cls="value")
            if key is not None and value is not None:
                fields.setdefault(key.text().strip(), set()).add(" ".join(value.text().split()))
        if fields.get("BaseType") != {name}:
            continue
        named = True
        # An item's id is its `Type`; a gem's `Type` lists its tags, and its id is its `ItemType`.
        for value in fields.get("Type", set()) | fields.get("ItemType", set()):
            if value.startswith(ID_PREFIX) and len(value) > len(ID_PREFIX):
                found.add(OwnItem(value, " ".join(sorted(fields.get("Class", ())))))
    if len(found) == 1:
        return found, None
    if found:
        return found, "its poe2db page gives this name %d ids" % len(found)
    return found, "its poe2db page gives this item no id" if named else "its poe2db page shows no item of this name"


# --------------------------------------------------------------------------
# The rows

def _row(name: str, kind: str, base_item: str | None, source: str, read: str, why: str | None) -> dict:
    row = {"name": name, "kind": kind, "base_item": base_item, "source": source, "read": read}
    if base_item is None:
        row["why"] = why
    return row


def _unlinked_row(combination: Combination, read: str) -> dict:
    name = _QUANTITY_RE.sub("", combination.text)
    if combination.tab == UNIQUE_TAB:
        kind, why = UNIQUE, WHY_UNIQUE
    elif name in UNLINKED:
        kind, why = UNLINKED[name]
    else:
        raise ExtractError("%s: %r links no item and is not a reward this tool knows; give it a kind in UNLINKED"
                           % (LIST_SLUG, combination.text))
    return _row(name, kind, None, poe2db.page_url(LIST_SLUG), read, why)


def _linked_row(combination: Combination, cache: Path, pages: dict, known: dict, unlisted: set[str]) -> dict:
    """The row of a reward that links its item; a gem's or quest item's own id is added to `unlisted`."""
    text, name, slug = combination.text, combination.item, combination.slug
    kinds = {LINK_KINDS[css] for css in combination.css.split() if css in LINK_KINDS}
    if len(kinds) != 1:
        raise ExtractError("%s: %r links an item of class %r, which is no kind this tool knows"
                           % (LIST_SLUG, text, combination.css))
    kind = kinds.pop()
    after = _AFTER_RE.match(combination.after)
    level = after.group(1) if after else None
    if after is None or (level is not None and kind != GEM and name not in STRAY_LEVEL):
        raise ExtractError("%s: %r says more than an item and a quantity" % (LIST_SLUG, text))
    url = poe2db.page_url(slug)
    if kind == ITEM and url in known:
        base_item, read = known[url]
        return _row(name, kind, base_item, url, read, None)
    record = pages.get(slug)
    if not _have(record, cache):
        raise ToolError("the page %s of %r is not in the cache %s; run `fetch`" % (slug, name, cache))
    if record["status"] == 404:
        own, why = set(), WHY_404
    else:
        own, why = own_items(poe2db._cached(cache, record), name)
    classes = {item.item_class for item in own}
    if any(CLASS_KINDS.get(item_class, ITEM) != kind for item_class in classes):
        raise ExtractError("%s: linked as kind %s, but its page's Class is %s"
                           % (name, kind, " and ".join(map(repr, sorted(classes)))))
    if kind == ITEM:
        if _UNCUT_RE.match(name):
            return _row(name, kind, None, url, record["fetched"], WHY_NO_LEVEL)
        return _row(name, kind, next(iter(own)).id if why is None else None, url, record["fetched"], why)
    unlisted.update(item.id for item in own)
    if kind == QUEST:
        # Without an id nothing was looked for in the hour, and only the page says why.
        return _row(name, kind, None, url, record["fetched"], WHY_NOT_IN_HOUR % "a quest item" if own else why)
    supports = {item_class == SUPPORT_CLASS for item_class in classes}
    if len(supports) != 1:
        raise ExtractError("%s: %s, so it cannot be told whether it is a skill or a support gem" % (name, why))
    if supports == {True}:
        if level is not None:
            raise ExtractError("%s: %r gives a support gem a level, which the game has no row text for"
                               % (LIST_SLUG, text))
        return _row("Support: " + name, kind, None, url, record["fetched"], WHY_NOT_IN_HOUR % "a support gem")
    title = "Skill: " + name if level is None else "Skill Level %s: %s" % (level, name)
    return _row(title, kind, None, url, record["fetched"], WHY_NOT_IN_HOUR % "a skill gem")


def quantity(combination: Combination, row: dict) -> int | None:
    """How many of the reward the combination gives; None for a reward the game words without a number."""
    if row["kind"] in WORDED_WITHOUT or row["name"] in ALONE:
        return None
    if combination.slug is not None:
        count = _AFTER_RE.match(combination.after).group(2)
        return 1 if count is None else int(count)
    counted = _QUANTITY_RE.search(combination.text)
    return 1 if counted is None else int(re.search(r"\d+", counted.group()).group())


def rewarded(cache: Path, known: dict[str, tuple[str, str]]) -> tuple[str, list[tuple[Combination, dict]], set[str]]:
    """(the day the cached combinations page was fetched, every combination of it with the row of its reward,
    the gems' and quest items' own ids the rows leave out)."""
    cache = Path(cache)
    pages = poe2db._load_index(cache)["pages"]
    record = pages.get(LIST_SLUG)
    if not _have(record, cache) or record["status"] != 200:
        raise ToolError("no cached page %s in %s; run `fetch`" % (LIST_SLUG, cache))
    unlisted: set[str] = set()
    pairs = []
    for combination in parse_list(poe2db._cached(cache, record)):
        if combination.slug is None:
            row = _unlinked_row(combination, record["fetched"])
        else:
            row = _linked_row(combination, cache, pages, known, unlisted)
        pairs.append((combination, row))
    return record["fetched"], pairs, unlisted


def build(cache: Path, known: dict[str, tuple[str, str]]) -> tuple[dict, set[str]]:
    """(rewards.json from the cached pages, the gems' and quest items' own ids it leaves out)."""
    _, pairs, unlisted = rewarded(cache, known)
    rows: dict[str, dict] = {}
    for _, row in pairs:
        if rows.setdefault(row["name"], row) != row:
            raise ExtractError("%s: two different rewards are named %r" % (LIST_SLUG, row["name"]))
    ordered = sorted(rows.values(), key=_sort_key)
    return {"schema": SCHEMA, "source_note": SOURCE_NOTE, "rows": ordered}, unlisted


# --------------------------------------------------------------------------
# The file's rules

def _sort_key(row: dict) -> tuple[str, str]:
    return row["name"].lower(), row["name"]


def _compared(name: str) -> str:
    """A name as the app compares it: lower case, letters, digits and single spaces only."""
    return " ".join("".join(c for c in name.lower() if c.isalnum() or c.isspace()).split())


def _row_problems(row: dict) -> list[str]:
    name, kind, base = row.get("name"), row.get("kind"), row.get("base_item")
    keys = ROW_KEYS + (["why"] if base is None else [])
    if list(row) != keys:
        return ["keys are not %s" % keys]
    problems = []
    if not isinstance(name, str) or not name or name != " ".join(name.split()):
        return ["the name is not one line of text"]
    if _QUANTITY_RE.search(name):
        problems.append("the name holds a quantity")
    if kind not in KINDS:
        problems.append("the kind %r is not one of %s" % (kind, ", ".join(KINDS)))
    if base is None:
        if not isinstance(row["why"], str) or not row["why"].strip():
            problems.append("no id and no reason")
    elif not isinstance(base, str) or not base.startswith(ID_PREFIX) or len(base) == len(ID_PREFIX) \
            or base != base.strip():
        problems.append("the id %r does not start %s" % (base, ID_PREFIX))
    else:
        if kind != ITEM:
            problems.append("the kind %r has an id; only an item has one" % (kind,))
        if _UNCUT_RE.match(name):
            problems.append("it names no level, so it has no id")
        level, number = _LEVEL_RE.search(name), _LAST_NUMBER_RE.search(base)
        if level and (number is None or int(number.group(1)) != int(level.group(1))):
            problems.append("its id %s does not end in its level, Level %s" % (base, level.group(1)))
    parts = urllib.parse.urlsplit(row["source"]) if isinstance(row["source"], str) else None
    if parts is None or parts.scheme != "https" or parts.netloc != poe2db.SITE_HOST:
        problems.append("the source %r is not a poe2db address" % (row["source"],))
    if not poe2db._is_iso_date(row["read"]):
        problems.append("the read date %r is not an ISO date" % (row["read"],))
    return problems


def check_data(data) -> list[str]:
    """Every way the table breaks its rules; empty when it keeps them."""
    if not isinstance(data, dict) or list(data) != FILE_KEYS:
        return ["keys are not %s" % FILE_KEYS]
    problems: list[str] = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not isinstance(data["source_note"], str) or "poe2db" not in data["source_note"]:
        problems.append("source_note does not name poe2db")
    rows = data["rows"]
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        return problems + ["rows is not a list of rows"]
    names: dict[str, str] = {}
    owners: dict[str, list[str]] = {}
    for row in rows:
        problems.extend("row %s: %s" % (row.get("name"), problem) for problem in _row_problems(row))
        name, base = row.get("name"), row.get("base_item")
        if isinstance(name, str):
            if _compared(name) in names:
                problems.append("the name %s is there twice (as %s)" % (name, names[_compared(name)]))
            names.setdefault(_compared(name), name)
        if isinstance(base, str):
            owners.setdefault(base, []).append(str(name))
    problems.extend("one id under two names: %s is the id of %s" % (base, " and ".join(owned))
                    for base, owned in owners.items() if len(owned) > 1)
    if all(isinstance(row.get("name"), str) for row in rows) and rows != sorted(rows, key=_sort_key):
        problems.append("the rows are not sorted by name")
    have = {row.get("name") for row in rows if row.get("base_item") is not None}
    problems.extend("%s has no row with an id" % name for name in REQUIRED if name not in have)
    return problems


def check_file(path: Path) -> list[str]:
    path = Path(path)
    if not path.is_file():
        return ["%s is missing; run `extract` first" % path]
    try:
        text, data = poe2db._read_data(path)
    except (UnicodeDecodeError, ValueError) as err:
        return ["%s: %s" % (path, err)]
    problems = check_data(data)
    if text != poe2db.dumps(data):
        problems.append("%s is not written as extract writes it" % path.name)
    return problems


# --------------------------------------------------------------------------
# One saved answer of the feed

def load_answer(path: Path) -> dict:
    """A saved answer of the feed with at least one market."""
    feed = price_feed.parse_feed(Path(path).read_bytes())
    try:
        # Every market must give a league, two ids and the units of each that traded.
        usable = feed is not None and feed["markets"] and all(
            isinstance(m["league"], str) and len(m["market_pair"]) == 2
            and all(isinstance(m["volume_traded"][key], int) for key in m["market_pair"]) for m in feed["markets"])
    except (KeyError, TypeError):
        usable = False
    if not usable:
        raise ToolError("%s is not an hour's answer of the feed" % path)
    return feed


def traded_keys(feed: dict, league: str, quotes: set[str]) -> tuple[set[str], set[str], set[str]]:
    """The ids that are a market key in the league, those with units on both sides of a market, and those
    of them that traded against one of `quotes`."""
    listed: set[str] = set()
    traded: set[str] = set()
    quoted: set[str] = set()
    for market in feed["markets"]:
        if market["league"] == league:
            pair = market["market_pair"]
            listed.update(pair)
            if all(market["volume_traded"][key] > 0 for key in pair):
                traded.update(pair)
                if quotes.intersection(pair):
                    quoted.update(pair)
    return listed, traded, quoted


def _without_folder(item_id: str) -> str:
    return item_id.rsplit("/", 1)[-1]


# --------------------------------------------------------------------------
# Extract, check, coverage

def write_data(path: Path, data: dict) -> None:
    """Write a data file whole or not at all."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    with open(tmp, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(poe2db.dumps(data))
    os.replace(tmp, path)


def extract(cache: Path, market: Path, price_ids: Path | None = None, out_file: Path | None = None, out=None) -> dict:
    """Write rewards.json from the cache. Returns the data as written."""
    out = out or sys.stdout
    out_file = Path(out_file) if out_file is not None else DEFAULT_DATA
    keys = {key for entry in load_answer(market)["markets"] for key in entry["market_pair"]}
    data, unlisted = build(cache, known_ids(price_ids or DEFAULT_PRICE_IDS))
    left_out = {_without_folder(item_id) for item_id in unlisted}
    listed = sorted(key for key in keys if _without_folder(key) in left_out)
    if listed:
        raise ExtractError("nothing written: %s lists a gem or quest item, and its reason would say that it does "
                           "not: %s" % (Path(market).name, ", ".join(listed)))
    problems = check_data(data)
    if problems:
        raise ExtractError("the table breaks the file rules, nothing written: " + "; ".join(problems[:8]))
    write_data(out_file, data)
    for row in data["rows"]:
        if row["base_item"] is None:
            print("no id for %s: %s" % (row["name"], row["why"]), file=out)
    print("%d gem and quest item ids, none a market key in %s, in any folder"
          % (len(unlisted), Path(market).name), file=out)
    print("wrote %s: %d rows, %d with an id" % (out_file, len(data["rows"]),
                                               sum(1 for row in data["rows"] if row["base_item"])), file=out)
    return data


def check(data_file: Path | None = None, out=None) -> list[str]:
    out = out or sys.stdout
    data_file = Path(data_file) if data_file is not None else DEFAULT_DATA
    problems = check_file(data_file)
    for problem in problems:
        print(problem, file=out)
    print("%s: %s" % (data_file, "%d problem(s)" % len(problems) if problems else "clean"), file=out)
    return problems


def coverage(market: Path, league: str = DEFAULT_LEAGUE, data_file: Path | None = None, out=None) -> None:
    """Print, per kind, how many rewards have an id and how many of those the league listed and traded."""
    out = out or sys.stdout
    data_file = Path(data_file) if data_file is not None else DEFAULT_DATA
    problems = check_file(data_file)
    if problems:
        raise ToolError("%s breaks the file rules: %s" % (data_file, "; ".join(problems[:8])))
    rows = poe2db._read_data(data_file)[1]["rows"]
    feed = load_answer(market)
    mine = sum(1 for entry in feed["markets"] if entry["league"] == league)
    if not mine:
        raise ToolError("%s holds no market of the league %r" % (market, league))
    quotes = {r["base_item"] for r in rows if r["name"] in REQUIRED}
    listed, traded, quoted = traded_keys(feed, league, quotes)
    change = _dt.datetime.fromtimestamp(feed["next_change_id"], _dt.timezone.utc)
    print("%s: next_change_id %d (%s UTC); %d markets in the answer, %d of them in %s"
          % (Path(market).name, feed["next_change_id"], change.strftime("%Y-%m-%d %H:%M"),
             len(feed["markets"]), mine, league), file=out)
    for label, some in [(kind, [r for r in rows if r["kind"] == kind]) for kind in KINDS] + [("all", rows)]:
        ids = [r["base_item"] for r in some if r["base_item"] is not None]
        print("%s: %d rewards, %d with an id, %d listed, %d traded"
              % (label, len(some), len(ids), sum(1 for i in ids if i in listed), sum(1 for i in ids if i in traded)),
              file=out)
    for label, names in (
            ("item without an id", [r["name"] for r in rows if r["kind"] == ITEM and r["base_item"] is None]),
            ("not listed", [r["name"] for r in rows if r["base_item"] and r["base_item"] not in listed]),
            ("listed, nothing traded", [r["name"] for r in rows if r["base_item"] in listed - traded]),
            ("traded, but against none of " + ", ".join(REQUIRED),
             [r["name"] for r in rows if r["base_item"] in traded - quoted])):
        print("%s: %s" % (label, ", ".join(names) or "none"), file=out)


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.expedition_helper.rewards",
        description="Developer-only: read every Runeshape reward and its base item id from poe2db.tw, write the "
                    "expedition helper's reward table from them, check it, and count what one hour of the "
                    "Currency Exchange feed prices.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{fetch,extract,check,coverage}")

    def caches(p):
        p.add_argument("--cache", type=Path, default=None,
                       help="the page cache, outside any git checkout "
                            "(default %%LOCALAPPDATA%%\\ExilePact2\\expedition-helper\\poe2db-cache)")
        p.add_argument("--price-ids", type=Path, default=DEFAULT_PRICE_IDS,
                       help="the crafting helper's id table, reused (default apps/crafting-helper/data/price-ids.json)")

    def market(p):
        p.add_argument("--market", type=Path, required=True,
                       help="a saved answer of the Currency Exchange feed (tools.crafting_helper.price_feed probe)")

    f = sub.add_parser("fetch", help="fetch robots.txt, the combinations page and every item page the cache lacks")
    caches(f)
    f.add_argument("--delay", type=float, default=poe2db.DEFAULT_DELAY,
                   help="seconds between requests (default %s, minimum %s)" % (poe2db.DEFAULT_DELAY, poe2db.MIN_DELAY))
    f.add_argument("--max-age", type=int, default=poe2db.DEFAULT_MAX_AGE,
                   help="days before the combinations page is asked for again (default %d)" % poe2db.DEFAULT_MAX_AGE)

    e = sub.add_parser("extract", help="write rewards.json from the cached pages")
    caches(e)
    market(e)
    e.add_argument("--out", type=Path, default=DEFAULT_DATA,
                   help="the file to write (default apps/expedition-helper/data/rewards.json)")

    c = sub.add_parser("check", help="hold rewards.json to its rules")
    v = sub.add_parser("coverage", help="count, per kind, the rewards with an id and those one saved hour traded")
    market(v)
    v.add_argument("--league", default=DEFAULT_LEAGUE, help="the league to count (default %s)" % DEFAULT_LEAGUE)
    for p in (c, v):
        p.add_argument("--data", type=Path, default=DEFAULT_DATA,
                       help="the file to read (default apps/expedition-helper/data/rewards.json)")
    return parser


def main(argv: list[str] | None = None, fetcher=None, clock=None) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.command == "check":
            return 1 if check(args.data) else 0
        if args.command == "coverage":
            coverage(args.market, args.league, args.data)
            return 0
        cache = args.cache if args.cache is not None else default_cache_dir()
        if args.command == "fetch":
            fetch(cache, args.price_ids, args.delay, args.max_age, fetcher=fetcher, clock=clock)
        else:
            extract(cache, args.market, args.price_ids, args.out)
    except (ToolError, OSError, KeyError, json.JSONDecodeError) as err:
        print("rewards: error: %s" % err, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
