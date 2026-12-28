"""tools/expedition_helper/rewards.py: every Runeshape reward's name, kind and exchange id, with no network.

Every case runs on small pages written here in the site's shape (invented
items and ids, beside the few real names a rule is about; never a saved
page), an injected fetcher that records each request, and an injected clock,
so nothing sends a request or sleeps.

The baseline is the site as a polite client must treat it (`Fetch`): robots
first, requests spaced by the delay, a page the cache or Crafting Helper's
table answers for never asked. The targets are the rows `extract` makes
(`Extract`), the rules `check` holds the file to (`Check`) and the counts
`coverage` reads off a feed answer (`Coverage`). Each keeps a negative control
beside it. `Shipped` runs the check on the file the app ships.
"""
import contextlib
import copy
import datetime
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db  # noqa: E402
from tools.expedition_helper import rewards  # noqa: E402

TODAY = datetime.date(2026, 12, 28)
ROBOTS = b"User-agent: *\nDisallow: /private/\n"
P = "Metadata/Items/"
LEAGUE = "Conquerors of Wraeclast"


def url(slug):
    return "https://poe2db.tw/us/" + slug


LIST_URL = url("Runeshape_Combinations")


class FakeClock:
    """A monotonic clock that only moves when slept on or told to."""

    def __init__(self):
        self.t = 1000.0
        self.sleeps = []
        self.day = TODAY

    def monotonic(self):
        return self.t

    def sleep(self, seconds):
        self.sleeps.append(seconds)
        self.t += seconds

    def today(self):
        return self.day


class FakeSite:
    """Serves `routes` (URL to a page's text, or to an int for an HTTP error) and records each request."""

    def __init__(self, clock, routes, robots=ROBOTS):
        self.clock = clock
        self.calls = []
        self.routes = dict(routes)
        self.routes[poe2db.ROBOTS_URL] = robots

    def __call__(self, address, user_agent):
        self.calls.append(address)
        self.user_agent = user_agent
        self.clock.t += 0.4
        answer = self.routes.get(address, 404)
        if isinstance(answer, int):
            return answer, b""
        return 200, answer if isinstance(answer, bytes) else answer.encode("utf-8")


def card(name, value):
    return '<div class="col"><div class="card name-value p-1"><div class="name">%s</div>' \
           '<div class="value">%s</div></div></div>' % (name, value)


def item_page(*panes):
    """An item page: each pane is (its BaseType, its Class, its id or None, whether the page opens on it)."""
    out = ["<!DOCTYPE html><html><body>"]
    for n, (name, item_class, value, active) in enumerate(panes):
        out.append('<div id="Pane%d" class="tab-pane fade%s"><div class="itemName">%s</div>'
                   % (n, " show active" if active else "", name))
        out.append(card("BaseType", name) + card("Class", item_class))
        if item_class.endswith(" Gems"):
            # A gem's own `Type` row holds its tags; its id stands in `ItemType`.
            out.append(card("Type", "Buff, Duration") + (card("ItemType", value) if value else ""))
        elif value:
            out.append(card("Type", value))
        out.append("</div>")
    return "".join(out + ["</body></html>"])


def item(name, value, item_class="Stackable Currency"):
    return item_page((name, item_class, value, True))


def entry(text, href=None, css="item_currency StackableCurrency", after=""):
    """One combination as the list page writes it: the reward, its level range, a price and its rune pictures."""
    if href is None:
        what = text + after
    else:
        what = '<a class="%s" data-hover="x" href="%s"><img src="x.webp" height="16" />%s</a> %s' \
               % (css, href, text, after)
    return ('<div class="col"><div class="d-flex"><div class="flex-shrink-0"></div><div class="flex-grow-1 ms-2">'
            '<div class="d-flex justify-content-between"><div><span>%s</span> <span class="default small">Lv70+</span>'
            '</div><div>1.1 <a href="Economy_divine"><img src="d.png"/></a></div></div>'
            '<div><a href="Glimmer_Rune"><img src="r.webp" data-bs-title="Glimmer Rune" /></a></div></div></div></div>'
            % what)


def list_page(tabs, everything=None):
    """The combinations page: one tab per kind, before them the tab that repeats every combination."""
    every = [e for entries in tabs.values() for e in entries] if everything is None else everything
    out = ["<!DOCTYPE html><html><body><div class='tab-content'>"]
    for tab_id, entries in [("RuneshapeCombinations", every)] + list(tabs.items()):
        out.append('<div id="%s" class="tab-pane fade"><h5 class="card-header">%s /%d</h5>%s</div>'
                   % (tab_id, tab_id, len(entries), "".join(entries)))
    out.append('<div id="MonsterRunes" class="tab-pane fade">%s</div>' % entry("Invented Monster Rune"))
    return "\n".join(out + ["</div></body></html>"])


GEM = "gemitem"
WHITE = "whiteitem SoulCore"
QUEST = "questitem QuestItem"
TABS = {
    "Alloys": [entry("Moth Alloy", "Moth_Alloy", after=" x2"), entry("Moth Alloy", "Moth_Alloy")],
    "Currency": [
        entry("Divine Orb", "Divine_Orb", after=" x10"),
        entry("Chaos Orb", "Chaos_Orb", after=" x3"),
        entry("Exalted Orb", "Exalted_Orb"),
        entry("Greater Exalted Orb", "Greater_Exalted_Orb", after="(Level 20) x3"),
        entry("Greater Exalted Orb", "Greater_Exalted_Orb"),
        entry("Dim Flux (Level 20)", "Dim_Flux_%28Level_20%29"),
        entry("5x Random Currency"),
        entry("Verisium Pile"),
    ],
    "Gems": [
        entry("Uncut Skill Gem (Level 20)", "Uncut_Skill_Gem_%28Level_20%29", "whiteitem UncutSkillGemStackable"),
        entry("Uncut Skill Gem"),
        entry("Moth Storm", "/us/Moth_Storm", GEM, "(Level 20)"),
        entry("Moth Storm", "/us/Moth_Storm", GEM),
        entry("Moth Link", "/us/Moth_Link", GEM),
    ],
    "Runes": [
        entry("Moth's Legacy", "Moths_Legacy", WHITE),
        entry("Greater Moth Rune", "Greater_Moth_Rune", WHITE),
        entry("Moth's Boon", "Moths_Boon", QUEST),
    ],
    "Uniques": [entry("Unique Ring"), entry("Very Rare Unique item")],
}
PAGES = {
    LIST_URL: list_page(TABS),
    url("Moth_Alloy"): item("Moth Alloy", P + "Currency/AlloyMoth"),
    url("Greater_Exalted_Orb"): item("Greater Exalted Orb", P + "Currency/ExaltedGreater"),
    url("Dim_Flux_%28Level_20%29"): item("Dim Flux (Level 20)", P + "Currency/DimFluxLevel20"),
    url("Uncut_Skill_Gem_%28Level_20%29"): item("Uncut Skill Gem (Level 20)", P + "Gems/SkillGemUncut20"),
    # An ascendancy grants a gem of the same name, and the page shows both.
    url("Moth_Storm"): item_page(("Moth Storm", "Skill Gems", P + "Gems/SkillGemMothStorm", True),
                                 ("Moth Storm", "Skill Gems", P + "Gems/SkillGemAscendancyMothStorm", False)),
    url("Moth_Link"): item("Moth Link", P + "Gems/SupportGemMothLink", "Support Gems"),
    # The page opens on a passive of the item's name that has no id; the item is its second tab, beside another item.
    url("Moths_Legacy"): item_page(("Moth's Legacy", "Passive", None, True),
                                   ("Moth's Legacy", "Augment", P + "SoulCores/RuneLegacy", False),
                                   ("Lantern Rune", "Augment", P + "SoulCores/RuneLantern", False)),
    url("Greater_Moth_Rune"): item("Greater Moth Rune", P + "SoulCores/RuneMothGreater", "Augment"),
    url("Moths_Boon"): item("Moth's Boon", P + "QuestItems/MothRune", "Quest Items"),
}
KNOWN = [("divine-orb", "Divine_Orb", P + "Currency/Divine"), ("chaos-orb", "Chaos_Orb", P + "Currency/Chaos"),
         ("exalted-orb", "Exalted_Orb", P + "Currency/Exalted"), ("moth-orb", "Moth_Orb", None)]
# What the cache must be asked for: every linked page Crafting Helper's table has no id for, in the page's order.
ASKED = ["Moth_Alloy", "Greater_Exalted_Orb", "Dim_Flux_%28Level_20%29", "Uncut_Skill_Gem_%28Level_20%29",
         "Moth_Storm", "Moth_Link", "Moths_Legacy", "Greater_Moth_Rune", "Moths_Boon"]


def market(a, b, va, vb, league=LEAGUE):
    return {"league": league, "market_id": a + "|" + b, "market_pair": [a, b], "volume_traded": {a: va, b: vb}}


MARKETS = [
    market(P + "Currency/Exalted", P + "Currency/Divine", 900, 5),
    market(P + "Currency/Exalted", P + "Currency/Chaos", 90, 30),
    market(P + "Currency/Exalted", P + "Currency/AlloyMoth", 40, 7),
    # Listed in the league, nothing traded.
    market(P + "Currency/Exalted", P + "SoulCores/RuneLegacy", 0, 0),
    # Traded, but in another league.
    market(P + "Currency/Exalted", P + "SoulCores/RuneMothGreater", 8, 2, "Standard"),
]


class RewardsTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.tmp = Path(self._tmp.name)
        self.cache = self.tmp / "cache"
        self.price_ids = self.tmp / "price-ids.json"
        self.market = self.tmp / "cx-1.json"
        self.out_file = self.tmp / "data" / "rewards.json"
        self.clock = FakeClock()
        self.price_ids.write_text(json.dumps({"schema": 1, "source_note": "poe2db", "rows": [
            {"id": i, "base_item": base, "source": url(slug), "read": "2026-12-18", "seen": None}
            for i, slug, base in KNOWN]}), encoding="utf-8")
        self.write_market(MARKETS)

    def write_market(self, markets):
        self.market.write_text(json.dumps({"next_change_id": 1798484400, "markets": markets}), encoding="utf-8")

    def run_tool(self, *argv, site=None):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = rewards.main(list(argv), fetcher=site, clock=self.clock)
        return code, out.getvalue(), err.getvalue()

    def fetch(self, site, *more):
        return self.run_tool("fetch", "--cache", str(self.cache), "--price-ids", str(self.price_ids), *more, site=site)

    def extract(self, *more):
        return self.run_tool("extract", "--cache", str(self.cache), "--price-ids", str(self.price_ids),
                             "--market", str(self.market), "--out", str(self.out_file), *more)

    def fetched(self, pages=PAGES):
        site = FakeSite(self.clock, pages)
        code, _, err = self.fetch(site)
        self.assertEqual(code, 0, err)
        return site

    def with_tabs(self, **tabs):
        """PAGES with some tabs of the list page replaced."""
        return {**PAGES, LIST_URL: list_page({**TABS, **tabs})}

    def rows(self):
        return {row["name"]: row for row in json.loads(self.out_file.read_bytes())["rows"]}

    def extracted(self, pages=PAGES):
        self.fetched(pages)
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        return self.rows()

    def refused(self, pages, *words):
        """The pages fetch, and extract stops on them with `words`, writing nothing."""
        self.fetched(pages)
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        for word in words:
            self.assertIn(word, err)
        self.assertFalse(self.out_file.exists())


class Fetch(RewardsTestCase):
    def test_robots_then_the_list_then_each_page_once_spaced_by_the_delay(self):
        site = self.fetched()
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL, LIST_URL] + [url(slug) for slug in ASKED])
        self.assertEqual(site.user_agent, poe2db.USER_AGENT)
        self.assertEqual(len(self.clock.sleeps), len(site.calls) - 1)
        for slept in self.clock.sleeps:
            self.assertAlmostEqual(slept, 3.0)

    def test_a_page_crafting_helpers_table_has_an_id_for_is_never_asked(self):
        site = self.fetched()
        for slug in ("Divine_Orb", "Chaos_Orb", "Exalted_Orb"):
            self.assertNotIn(url(slug), site.calls)
        # Control: a row of that table without an id answers nothing, so its page is asked.
        pages = self.with_tabs(Alloys=[entry("Moth Orb", "Moth_Orb")])
        pages[url("Moth_Orb")] = item("Moth Orb", P + "Currency/MothOrb")
        self.clock.day += datetime.timedelta(days=7)
        self.assertIn(url("Moth_Orb"), self.fetched(pages).calls)

    def test_a_second_run_asks_nothing(self):
        self.fetched()
        again = FakeSite(self.clock, PAGES)
        code, out, err = self.fetch(again)
        self.assertEqual(code, 0, err)
        self.assertEqual(again.calls, [])
        self.assertIn("nothing asked", out)

    def test_an_old_list_page_is_asked_again_and_the_item_pages_are_not(self):
        self.fetched()
        self.clock.day += datetime.timedelta(days=6)
        self.assertEqual(self.fetched().calls, [])
        self.clock.day += datetime.timedelta(days=1)
        self.assertEqual(self.fetched().calls, [poe2db.ROBOTS_URL, LIST_URL])

    def test_a_second_run_asks_only_for_what_is_missing(self):
        self.fetched()
        (self.cache / "Moth_Link.html").unlink()
        self.assertEqual(self.fetched().calls, [poe2db.ROBOTS_URL, url("Moth_Link")])

    def test_a_page_that_is_not_there_is_recorded_and_not_asked_again(self):
        pages = {**PAGES, url("Greater_Moth_Rune"): 404}
        self.fetched(pages)
        self.assertEqual(self.fetched(pages).calls, [])
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        row = self.rows()["Greater Moth Rune"]
        self.assertIsNone(row["base_item"])
        self.assertIn("404", row["why"])

    def test_any_other_answer_stops_the_run_and_is_asked_again(self):
        site = FakeSite(self.clock, {**PAGES, url("Greater_Exalted_Orb"): 503})
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("HTTP 503", err)
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL, LIST_URL, url("Moth_Alloy"), url("Greater_Exalted_Orb")])
        self.assertEqual(self.fetched().calls, [poe2db.ROBOTS_URL] + [url(slug) for slug in ASKED[1:]])

    def test_a_list_page_that_does_not_answer_stops_the_run(self):
        site = FakeSite(self.clock, {**PAGES, LIST_URL: 404})
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("HTTP 404", err)
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL, LIST_URL])

    def test_what_robots_disallows_is_never_asked_for(self):
        site = FakeSite(self.clock, PAGES, robots=b"User-agent: *\nDisallow: /us/Moth_Link\n")
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("robots.txt disallows Moth_Link", err)
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL, LIST_URL])
        site = FakeSite(self.clock, PAGES, robots=b"User-agent: *\nDisallow: /us/\n")
        self.clock.day += datetime.timedelta(days=30)
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL])

    def test_a_link_that_is_not_one_page_of_the_site_stops_the_run(self):
        for href in ("https://example.com/us/Moth", "//example.com/Moth", "../Moth", "/kr/Moth", "Moth?x=1", ""):
            with self.subTest(href=href):
                site = FakeSite(self.clock, self.with_tabs(Alloys=[entry("Moth", href)]))
                self.clock.day += datetime.timedelta(days=30)
                code, _, err = self.fetch(site)
                self.assertEqual(code, 1)
                self.assertIn("not one page of the site", err)
                self.assertEqual(site.calls, [poe2db.ROBOTS_URL, LIST_URL])

    def test_the_cache_is_refused_inside_a_git_checkout(self):
        site = FakeSite(self.clock, PAGES)
        code, _, err = self.run_tool("fetch", "--cache", str(ROOT / "rewards-cache"), "--price-ids",
                                     str(self.price_ids), site=site)
        self.assertEqual(code, 1)
        self.assertIn("inside the git checkout", err)
        self.assertEqual(site.calls, [])
        self.assertFalse((ROOT / "rewards-cache").exists())

    def test_a_delay_under_the_minimum_is_refused(self):
        site = FakeSite(self.clock, PAGES)
        code, _, err = self.fetch(site, "--delay", "1.5")
        self.assertEqual(code, 1)
        self.assertIn("minimum", err)
        self.assertEqual(site.calls, [])
        # Control: the minimum itself is accepted.
        code, _, err = self.fetch(site, "--delay", "2")
        self.assertEqual(code, 0, err)


class Extract(RewardsTestCase):
    def test_one_row_per_distinct_reward_sorted_by_name(self):
        rows = self.extracted()
        self.assertEqual(list(rows), [
            "Chaos Orb", "Dim Flux (Level 20)", "Divine Orb", "Exalted Orb", "Greater Exalted Orb",
            "Greater Moth Rune", "Moth Alloy", "Moth's Boon", "Moth's Legacy", "Random Currency",
            "Skill Level 20: Moth Storm", "Skill: Moth Storm", "Support: Moth Link", "Uncut Skill Gem",
            "Uncut Skill Gem (Level 20)", "Unique Ring", "Verisium Pile", "Very Rare Unique item"])
        raw = self.out_file.read_bytes()
        self.assertNotIn(b"\r", raw)
        data = json.loads(raw)
        self.assertEqual(list(data), ["schema", "source_note", "rows"])

    def test_a_row_holds_its_id_its_source_and_the_day_it_was_read(self):
        rows = self.extracted()
        self.assertEqual(rows["Moth Alloy"], {"name": "Moth Alloy", "kind": "item",
                                              "base_item": P + "Currency/AlloyMoth",
                                              "source": url("Moth_Alloy"), "read": "2026-12-28"})
        # Reused from Crafting Helper's table, with the day it was read there.
        self.assertEqual(rows["Divine Orb"], {"name": "Divine Orb", "kind": "item", "base_item": P + "Currency/Divine",
                                              "source": url("Divine_Orb"), "read": "2026-12-18"})

    def test_the_kinds(self):
        kinds = {name: row["kind"] for name, row in self.extracted().items()}
        self.assertEqual({name for name, kind in kinds.items() if kind != "item"}, {
            "Random Currency", "Skill Level 20: Moth Storm", "Skill: Moth Storm", "Support: Moth Link",
            "Unique Ring", "Very Rare Unique item", "Moth's Boon"})
        self.assertEqual(kinds["Random Currency"], "random")
        self.assertEqual(kinds["Skill: Moth Storm"], "gem")
        self.assertEqual(kinds["Unique Ring"], "unique")
        self.assertEqual(kinds["Moth's Boon"], "quest")

    def test_every_row_without_an_id_says_why(self):
        rows = self.extracted()
        without = {name for name, row in rows.items() if row["base_item"] is None}
        self.assertEqual(without, {
            "Random Currency", "Skill Level 20: Moth Storm", "Skill: Moth Storm", "Support: Moth Link",
            "Unique Ring", "Very Rare Unique item", "Moth's Boon", "Uncut Skill Gem", "Verisium Pile"})
        for name in without:
            self.assertTrue(rows[name]["why"].strip(), name)
        self.assertIn("names no level", rows["Uncut Skill Gem"]["why"])
        self.assertNotIn("why", rows["Uncut Skill Gem (Level 20)"])

    def test_a_gem_or_quest_item_with_an_id_says_it_was_not_in_the_hours_data(self):
        rows = self.extracted()
        for name, what in (("Skill: Moth Storm", "a skill gem"), ("Support: Moth Link", "a support gem"),
                           ("Moth's Boon", "a quest item")):
            with self.subTest(name=name):
                self.assertEqual(rows[name]["why"],
                                 what + "; its own item id was not in the hour of GGG's data that was read")

    def test_a_quest_item_whose_page_gave_no_id_keeps_that_pages_reason(self):
        # No id was looked for in the hour, so a reason about the hour would claim a look nobody took.
        slug, name = url("Moths_Boon"), "Moth's Boon"
        for page, why in ((404, "its poe2db page answered HTTP 404"),
                          (item_page((name, "Quest Items", None, True)), "its poe2db page gives this item no id"),
                          (item("Lantern Boon", P + "QuestItems/Lantern", "Quest Items"),
                           "its poe2db page shows no item of this name")):
            with self.subTest(why=why):
                (self.cache / "index.json").unlink(missing_ok=True)
                row = self.extracted({**PAGES, slug: page})[name]
                self.assertEqual((row["kind"], row["base_item"], row["why"]), ("quest", None, why))

    def test_an_item_is_the_tab_with_its_name_not_the_tab_the_page_opens_on(self):
        self.assertEqual(self.extracted()["Moth's Legacy"]["base_item"], P + "SoulCores/RuneLegacy")

    def test_a_page_about_another_item_gives_no_id(self):
        pages = {**PAGES, url("Greater_Moth_Rune"): item("Lesser Moth Rune", P + "SoulCores/RuneMothLesser")}
        row = self.extracted(pages)["Greater Moth Rune"]
        self.assertIsNone(row["base_item"])
        self.assertIn("no item of this name", row["why"])

    def test_two_ids_under_the_items_name_give_none(self):
        name = "Greater Moth Rune"
        pages = {**PAGES, url("Greater_Moth_Rune"): item_page((name, "Augment", P + "SoulCores/A", True),
                                                               (name, "Augment", P + "SoulCores/B", False))}
        row = self.extracted(pages)[name]
        self.assertIsNone(row["base_item"])
        self.assertIn("2 ids", row["why"])

    def test_a_meta_gem_is_a_skill_gem(self):
        pages = {**PAGES, url("Moth_Storm"): item("Moth Storm", P + "Gems/SkillGemMothStorm", "Meta Skill Gem")}
        self.assertEqual(self.extracted(pages)["Skill: Moth Storm"]["kind"], "gem")

    def test_a_gem_page_that_does_not_say_which_gem_it_is_stops_the_run(self):
        self.refused({**PAGES, url("Moth_Link"): 404}, "Moth Link", "404", "skill or a support gem")
        self.clock.day += datetime.timedelta(days=30)
        (self.cache / "index.json").unlink()
        both = item_page(("Moth Link", "Skill Gems", P + "Gems/A", True), ("Moth Link", "Support Gems", P + "B", False))
        self.refused({**PAGES, url("Moth_Link"): both}, "Moth Link", "skill or a support gem")

    def test_two_rewards_with_one_id_stop_the_run(self):
        self.refused({**PAGES, url("Greater_Moth_Rune"): item("Greater Moth Rune", P + "Currency/AlloyMoth")},
                     "one id", "Greater Moth Rune", "Moth Alloy")

    def test_a_level_the_id_does_not_carry_stops_the_run(self):
        slug = "Uncut_Skill_Gem_%28Level_20%29"
        self.refused({**PAGES, url(slug): item("Uncut Skill Gem (Level 20)", P + "Gems/SkillGemUncut19")},
                     "Uncut Skill Gem (Level 20)", "SkillGemUncut19")

    def test_a_level_beside_an_item_it_is_not_known_for_stops_the_run(self):
        self.refused(self.with_tabs(Alloys=[entry("Moth Alloy", "Moth_Alloy", after="(Level 3) x2")]),
                     "Moth Alloy (Level 3) x2")

    def test_a_reward_without_a_link_that_is_not_known_stops_the_run(self):
        self.refused(self.with_tabs(Alloys=[entry("Invented Heap")]), "Invented Heap")

    def test_a_support_gem_with_a_level_stops_the_run(self):
        self.refused(self.with_tabs(Alloys=[entry("Moth Link", "/us/Moth_Link", GEM, "(Level 5)")]),
                     "Moth Link", "support gem")

    def test_a_link_of_another_kind_stops_the_run(self):
        self.refused(self.with_tabs(Alloys=[entry("Moth Alloy", "Moth_Alloy", "passiveitem")]), "passiveitem")

    def test_a_page_that_says_another_kind_than_the_link_stops_the_run(self):
        self.refused({**PAGES, url("Greater_Moth_Rune"): item("Greater Moth Rune", P + "X/Y", "Quest Items")},
                     "Greater Moth Rune", "Quest Items")

    def test_tabs_that_do_not_hold_every_combination_stop_the_run(self):
        every = [e for entries in TABS.values() for e in entries]
        for changed in (every + [entry("Moth Orb", "Moth_Orb")], every[1:]):
            with self.subTest(entries=len(changed)):
                site = FakeSite(self.clock, {**PAGES, LIST_URL: list_page(TABS, changed)})
                self.clock.day += datetime.timedelta(days=30)
                code, _, err = self.fetch(site)
                self.assertEqual(code, 1)
                self.assertIn("do not hold the same combinations", err)

    def test_a_missing_tab_stops_the_run(self):
        site = FakeSite(self.clock, {**PAGES, LIST_URL: PAGES[LIST_URL].replace('id="Uniques"', 'id="Unique"')})
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("Uniques", err)

    def test_a_page_that_was_not_fetched_stops_the_run(self):
        self.fetched()
        (self.cache / "Moth_Link.html").unlink()
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        self.assertIn("Moth_Link", err)
        self.assertIn("fetch", err)
        self.assertFalse(self.out_file.exists())

    def test_a_gem_or_quest_item_the_hour_lists_stops_the_run(self):
        # Their reason says their id was not in the hour that was read, so an hour that lists one must not pass.
        for base in ("Gems/SkillGemMothStorm", "Gems/SkillGemAscendancyMothStorm", "Gems/SupportGemMothLink",
                     "QuestItems/MothRune"):
            with self.subTest(base=base):
                self.write_market(MARKETS + [market(P + "Currency/Exalted", P + base, 3, 1)])
                self.refused(PAGES, P + base, "lists a gem or quest item")
        # Control: the hour without them passes, and says how many it looked for.
        self.write_market(MARKETS)
        code, out, err = self.extract()
        self.assertEqual(code, 0, err)
        self.assertIn("4 gem and quest item ids, none a market key", out)

    def test_an_hour_that_lists_one_under_another_folder_stops_the_run(self):
        # The feed keeps gems under two folders, so an id is looked for by its last part.
        for base in ("Gem/SkillGemMothStorm", "Gem/SupportGemMothLink", "QuestItems/Lantern/MothRune"):
            with self.subTest(base=base):
                self.write_market(MARKETS + [market(P + "Currency/Exalted", P + base, 3, 1)])
                self.refused(PAGES, P + base, "lists a gem or quest item")
        # Control: an id that only starts or ends like one of them is another item.
        self.write_market(MARKETS + [market(P + "Currency/Exalted", P + "Gem/SupportGemMothLinkTwo", 3, 1),
                                     market(P + "Currency/Exalted", P + "Gem/GreatSupportGemMothLink", 3, 1)])
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)

    def test_a_file_that_is_no_feed_answer_stops_the_run(self):
        self.fetched()
        self.market.write_text('{"markets": []}', encoding="utf-8")
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        self.assertIn("not an hour's answer of the feed", err)


def row(name, kind="item", base=None, slug=None, why=None):
    made = {"name": name, "kind": kind, "base_item": base, "source": url(slug or name.replace(" ", "_")),
            "read": "2026-12-28"}
    if base is None:
        made["why"] = why or "an invented reason"
    return made


def table(*rows):
    base = [row("Chaos Orb", base=P + "Currency/Chaos"), row("Divine Orb", base=P + "Currency/Divine"),
            row("Exalted Orb", base=P + "Currency/Exalted"), row("Unique Ring", "unique")]
    return {"schema": 1, "source_note": "poe2db", "rows": sorted(base + list(rows), key=lambda r: r["name"].lower())}


class Check(RewardsTestCase):
    def problems(self, data):
        return rewards.check_data(data)

    def assertProblem(self, data, *words):
        found = "\n".join(self.problems(data))
        for word in words:
            self.assertIn(word, found)

    def test_a_clean_table_has_no_problem(self):
        self.assertEqual(self.problems(table()), [])
        self.assertEqual(self.problems(table(row("Uncut Skill Gem"), row("Uncut Skill Gem (Level 7)",
                                                                         base=P + "Gems/SkillGemUncut7"))), [])

    def test_a_duplicate_name(self):
        self.assertProblem(table(row("Moth Orb"), row("Moth Orb")), "Moth Orb", "twice")
        # The app compares names without case and marks, so two names that differ only there are one.
        self.assertProblem(table(row("Moth's Orb"), row("moths orb")), "twice")

    def test_an_unknown_kind(self):
        for kind in ("currency", "Item", "", None):
            with self.subTest(kind=kind):
                self.assertProblem(table(row("Moth Orb", kind)), "Moth Orb", "kind")
        for kind in rewards.KINDS:
            with self.subTest(kind=kind):
                self.assertEqual(self.problems(table(row("Moth Orb", kind))), [])

    def test_a_row_with_neither_an_id_nor_a_reason(self):
        for why in ("", "  ", None):
            with self.subTest(why=why):
                broken = row("Moth Orb")
                broken["why"] = why
                self.assertProblem(table(broken), "Moth Orb", "no id and no reason")
        broken = row("Moth Orb")
        del broken["why"]
        self.assertProblem(table(broken), "Moth Orb")

    def test_a_missing_quote_currency(self):
        for name in ("Exalted Orb", "Chaos Orb", "Divine Orb"):
            with self.subTest(name=name):
                data = table()
                data["rows"] = [r for r in data["rows"] if r["name"] != name]
                self.assertProblem(data, "%s has no row with an id" % name)
                data = table()
                index = [r["name"] for r in data["rows"]].index(name)
                data["rows"][index] = row(name)
                self.assertProblem(data, "%s has no row with an id" % name)

    def test_an_uncut_gem_without_a_level_has_no_id(self):
        for name in ("Uncut Skill Gem", "Uncut Spirit Gem", "Uncut Support Gem"):
            with self.subTest(name=name):
                self.assertProblem(table(row(name, base=P + "Gems/SkillGemUncut20")), name, "names no level")

    def test_a_level_and_an_id_that_disagree(self):
        self.assertProblem(table(row("Uncut Skill Gem (Level 7)", base=P + "Gems/SkillGemUncut17")), "Level 7")

    def test_only_an_item_has_an_id(self):
        for kind in ("gem", "unique", "random", "quest"):
            with self.subTest(kind=kind):
                self.assertProblem(table(row("Moth Orb", kind, P + "Currency/Moth")), "Moth Orb", kind)

    def test_one_id_under_two_names(self):
        self.assertProblem(table(row("Moth Orb", base=P + "A/B"), row("Dim Orb", base=P + "A/B")), P + "A/B")

    def test_a_quantity_in_a_name(self):
        for name in ("3x Moth Orb", "Moth Orb x3", " Moth Orb", "Moth  Orb", ""):
            with self.subTest(name=name):
                self.assertProblem(table(row(name, slug="Moth_Orb")), "name")

    def test_a_bad_id_source_or_date(self):
        for key, value in (("base_item", "Currency/Moth"), ("base_item", P), ("source", "https://example.com/us/M"),
                           ("source", None), ("read", "28.12.2026"), ("read", None)):
            with self.subTest(key=key, value=value):
                broken = row("Moth Orb", base=P + "Currency/Moth")
                broken[key] = value
                self.assertProblem(table(broken), "Moth Orb")

    def test_rows_out_of_order_and_wrong_keys(self):
        data = table()
        data["rows"].reverse()
        self.assertProblem(data, "sorted")
        self.assertProblem({"rows": []}, "keys")
        extra = copy.deepcopy(table())
        extra["rows"][0]["price"] = 1
        self.assertProblem(extra, "Chaos Orb")

    def test_the_command_exits_1_on_a_problem_and_0_without(self):
        self.out_file.parent.mkdir()
        self.out_file.write_text(rewards.poe2db.dumps(table()), encoding="utf-8", newline="\n")
        code, out, _ = self.run_tool("check", "--data", str(self.out_file))
        self.assertEqual(code, 0, out)
        self.assertIn("clean", out)
        self.out_file.write_text(rewards.poe2db.dumps(table(row("Moth", "x"))), encoding="utf-8", newline="\n")
        self.assertEqual(self.run_tool("check", "--data", str(self.out_file))[0], 1)
        self.out_file.write_text(json.dumps(table()), encoding="utf-8")
        code, out, _ = self.run_tool("check", "--data", str(self.out_file))
        self.assertEqual(code, 1)
        self.assertIn("not written as extract writes it", out)
        self.out_file.unlink()
        code, out, _ = self.run_tool("check", "--data", str(self.out_file))
        self.assertEqual(code, 1)
        self.assertIn("missing", out)


class Coverage(RewardsTestCase):
    def coverage(self, *more):
        return self.run_tool("coverage", "--market", str(self.market), "--data", str(self.out_file), *more)

    def test_the_counts_per_kind(self):
        self.extracted()
        code, out, err = self.coverage()
        self.assertEqual(code, 0, err)
        lines = out.splitlines()
        # 9 of the 11 items have an id; the feed lists 5 of them in the league, and 4 traded there.
        self.assertIn("item: 11 rewards, 9 with an id, 5 listed, 4 traded", lines)
        self.assertIn("gem: 3 rewards, 0 with an id, 0 listed, 0 traded", lines)
        self.assertIn("unique: 2 rewards, 0 with an id, 0 listed, 0 traded", lines)
        self.assertIn("random: 1 rewards, 0 with an id, 0 listed, 0 traded", lines)
        self.assertIn("quest: 1 rewards, 0 with an id, 0 listed, 0 traded", lines)
        self.assertIn("all: 18 rewards, 9 with an id, 5 listed, 4 traded", lines)
        self.assertIn("listed, nothing traded: Moth's Legacy", lines)
        self.assertIn("5 markets in the answer, 4 of them in %s" % LEAGUE, out)

    def test_a_reward_traded_only_against_another_item_is_named(self):
        # The app prices an item from its trades against the three quote currencies, so such a trade gives no price.
        self.extracted()
        line = "traded, but against none of Exalted Orb, Chaos Orb, Divine Orb: "
        self.assertIn(line + "none", self.coverage()[1].splitlines())
        self.write_market(MARKETS + [market(P + "Currency/AlloyMoth", P + "SoulCores/RuneLegacy", 2, 1)])
        _, out, _ = self.coverage()
        self.assertIn(line + "Moth's Legacy", out.splitlines())
        self.assertIn("item: 11 rewards, 9 with an id, 5 listed, 5 traded", out.splitlines())

    def test_another_league_counts_its_own_trades(self):
        self.extracted()
        code, out, err = self.coverage("--league", "Standard")
        self.assertEqual(code, 0, err)
        self.assertIn("item: 11 rewards, 9 with an id, 2 listed, 2 traded", out.splitlines())

    def test_a_league_the_answer_does_not_hold(self):
        self.extracted()
        code, _, err = self.coverage("--league", "Invented League")
        self.assertEqual(code, 1)
        self.assertIn("Invented League", err)

    def test_a_file_that_is_no_feed_answer(self):
        self.extracted()
        for text in ("{}", '{"markets": []}', "[]", "not json"):
            with self.subTest(text=text):
                self.market.write_text(text, encoding="utf-8")
                code, _, err = self.coverage()
                self.assertEqual(code, 1)
                self.assertIn("not an hour's answer of the feed", err)


class Shipped(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads(rewards.DEFAULT_DATA.read_bytes())
        cls.rows = {row["name"]: row for row in cls.data["rows"]}

    def test_the_file_the_app_ships_is_clean(self):
        self.assertEqual(rewards.check_file(rewards.DEFAULT_DATA), [])

    def test_the_ids_are_the_ones_crafting_helper_ships(self):
        known = rewards.known_ids(rewards.DEFAULT_PRICE_IDS)
        shared = [row for row in self.rows.values() if row["source"] in known]
        self.assertGreaterEqual(len(shared), 40)
        for row in shared:
            with self.subTest(name=row["name"]):
                self.assertEqual((row["base_item"], row["read"]), known[row["source"]])

    def test_every_kind_is_there_and_most_items_have_an_id(self):
        self.assertEqual({row["kind"] for row in self.rows.values()}, set(rewards.KINDS))
        # A table cut short would pass `check`; on 2026-12-28 the page held 285 rewards, 200 with an id.
        self.assertGreaterEqual(len(self.rows), 270)
        self.assertGreaterEqual(sum(1 for row in self.rows.values() if row["base_item"]), 190)

    def test_no_reason_speaks_of_the_exchange(self):
        # Whether one answer of the feed lists everything that traded is not established.
        reasons = [row["why"] for row in self.rows.values() if row["base_item"] is None]
        self.assertGreaterEqual(len(reasons), 80)
        self.assertEqual([why for why in reasons if "exchange" in why.lower()], [])
        # Control: the reasons that name the hour are there.
        self.assertTrue(any("not in the hour of GGG's data that was read" in why for why in reasons))

    def test_an_uncut_gem_has_an_id_only_with_its_level(self):
        self.assertIsNone(self.rows["Uncut Skill Gem"]["base_item"])
        self.assertTrue(self.rows["Uncut Skill Gem (Level 20)"]["base_item"].endswith("SkillGemUncut20"))


if __name__ == "__main__":
    unittest.main()
