"""tools/expedition_helper/runes.py: the runes of every combination and the ratings of each rune, with no network.

The combinations page and the item pages are small ones written here in the
site's shape (invented items, beside the few real names a rule is about; never
a saved page), put straight into a cache, as `rewards.py fetch` leaves it.

The baseline is `rewards.json`, which the runes on the page do not change
(`Baseline`). The targets are the combinations `extract` writes and what stops
it (`Extract`), the rules `check` holds both files to (`CheckCombinations`,
`CheckRatings`) and what `compare` counts (`Compare`). Each keeps a negative
control beside it. `Shipped` runs the rules on the files the app ships.
"""
import contextlib
import copy
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db  # noqa: E402
from tools.expedition_helper import rewards, runes  # noqa: E402

READ = "2026-12-28"
P = "Metadata/Items/"


def url(slug):
    return "https://poe2db.tw/us/" + slug


def tile(name, title=None, href=None):
    title = "Level 12 - 74 %s Rune" % name if title is None else title
    return '<a href="%s"><img src="r.webp" data-bs-title="%s" /></a>' % (href or name + "_Rune", title)


def entry(text, tiles, href=None, css="item_currency StackableCurrency", after=""):
    """One combination as the list page writes it: the reward, its level range, a price and its runes' tiles."""
    what = text if href is None else '<a class="%s" href="%s"><img src="x.webp" />%s</a> %s' % (css, href, text, after)
    pictures = "".join(tile(t) if isinstance(t, str) else tile(*t) for t in tiles)
    return ('<div class="col"><div class="flex-grow-1 ms-2"><div class="d-flex justify-content-between"><div>'
            '<span>%s</span> <span class="default small">Lv70+</span></div><div>1.1 <a href="Economy_divine">'
            '<img src="d.png"/></a></div></div><div>%s</div></div></div>' % (what, pictures))


def list_page(tabs):
    every = [e for entries in tabs.values() for e in entries]
    return "".join('<div id="%s" class="tab-pane">%s</div>' % (tab, "".join(entries))
                   for tab, entries in [("RuneshapeCombinations", every)] + list(tabs.items()))


def gem_page(name, item_class, value):
    rows = [("BaseType", name), ("Class", item_class), ("ItemType", value)]
    return '<div class="tab-pane">%s</div>' % "".join(
        '<div class="name-value"><div class="name">%s</div><div class="value">%s</div></div>' % row for row in rows)


GEM = "gemitem"
TABS = {
    "Alloys": [entry("Moth Alloy", ["Fire", "Cold"], "Moth_Alloy", after=" x2"),
               entry("Moth Alloy", ["Cold", "Fire", "Cold"], "Moth_Alloy")],
    "Currency": [
        entry("Divine Orb", ["Power", "Oath"], "Divine_Orb", after=" x10"),
        entry("Chaos Orb", ["Ward"], "Chaos_Orb"),
        entry("Greater Exalted Orb", ["Sky", "Tidal"], "Greater_Exalted_Orb", after="(Level 20) x3"),
        entry("Exalted Orb", ["Sky"], "Exalted_Orb"),
        entry("5x Random Currency", ["Adaptive", "Opulent"]),
        entry("Verisium Pile", ["Cyclonic", "Sky", "Ward"]),
    ],
    "Gems": [entry("Moth Storm", ["Rage", "Time"], "/us/Moth_Storm", GEM, "(Level 20)"),
             entry("Moth Storm", ["Rage"], "/us/Moth_Storm", GEM),
             entry("Moth Link", [("Moon", " Moon Rune"), ("Life", None, "/us/Life_Rune")], "/us/Moth_Link", GEM)],
    "Runes": [],
    "Uniques": [entry("Unique Ring", ["Bait"])],
}
PAGES = {
    "Moth_Storm": gem_page("Moth Storm", "Skill Gems", P + "Gems/SkillGemMothStorm"),
    "Moth_Link": gem_page("Moth Link", "Support Gems", P + "Gems/SupportGemMothLink"),
}
KNOWN = {"Divine_Orb": "Divine", "Chaos_Orb": "Chaos", "Exalted_Orb": "Exalted",
         "Greater_Exalted_Orb": "ExaltedGreater", "Moth_Alloy": "AlloyMoth"}
WANTED = [
    ("Chaos Orb", 1, ["Ward"]),
    ("Divine Orb", 10, ["Power", "Oath"]),
    ("Exalted Orb", 1, ["Sky"]),
    ("Greater Exalted Orb", 3, ["Sky", "Tidal"]),
    ("Moth Alloy", 1, ["Cold", "Fire", "Cold"]),
    ("Moth Alloy", 2, ["Fire", "Cold"]),
    ("Random Currency", None, ["Adaptive", "Opulent"]),
    ("Skill Level 20: Moth Storm", None, ["Rage", "Time"]),
    ("Skill: Moth Storm", None, ["Rage"]),
    ("Support: Moth Link", None, ["Moon", "Life"]),
    ("Unique Ring", None, ["Bait"]),
    ("Verisium Pile", None, ["Cyclonic", "Sky", "Ward"]),
]


class RunesTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.tmp = Path(self._tmp.name)
        self.cache = self.tmp / "cache"
        self.price_ids = self.tmp / "price-ids.json"
        self.rewards_file = self.tmp / "rewards.json"
        self.data_file = self.tmp / "data" / "combinations.json"
        self.price_ids.write_text(json.dumps({"rows": [
            {"base_item": P + "Currency/" + base, "source": url(slug), "read": "2026-12-18"}
            for slug, base in KNOWN.items()]}), encoding="utf-8")
        self.put(TABS)
        rewards.write_data(self.rewards_file, rewards.build(self.cache, rewards.known_ids(self.price_ids))[0])

    def put(self, tabs):
        """Leave the cache as `fetch` does, with these combinations."""
        self.cache.mkdir(exist_ok=True)
        pages = {}
        for slug, text in {**PAGES, rewards.LIST_SLUG: list_page(tabs)}.items():
            pages[slug] = {"slug": slug, "url": url(slug), "fetched": READ, "status": 200,
                           "file": rewards._file_name(slug)}
            (self.cache / pages[slug]["file"]).write_text(text, encoding="utf-8")
        poe2db._save_index(self.cache, {"schema": 1, "pages": pages})

    def run_tool(self, *argv):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = runes.main(list(argv))
        return code, out.getvalue(), err.getvalue()

    def cached(self):
        return ["--cache", str(self.cache), "--price-ids", str(self.price_ids), "--rewards", str(self.rewards_file)]

    def extract(self):
        return self.run_tool("extract", *self.cached(), "--out", str(self.data_file))

    def compare(self):
        return self.run_tool("compare", *self.cached(), "--data", str(self.data_file))

    def extracted(self):
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        return json.loads(self.data_file.read_bytes())

    def refused(self, tabs, *words):
        """`extract` stops on these combinations with `words`, writing nothing."""
        self.put({**TABS, **tabs})
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        for word in words:
            self.assertIn(word, err)
        self.assertFalse(self.data_file.exists())


class Baseline(RunesTestCase):
    def test_the_runes_of_a_page_do_not_change_the_reward_table(self):
        before = self.rewards_file.read_bytes()
        self.put({tab: [e.replace("Sky", "Cold").replace("Fire", "Glimmer") for e in entries]
                  for tab, entries in TABS.items()})
        self.assertEqual(poe2db.dumps(rewards.build(self.cache, rewards.known_ids(self.price_ids))[0]).encode(), before)


class Extract(RunesTestCase):
    def test_every_combination_has_its_reward_quantity_and_runes_in_order(self):
        data = self.extracted()
        self.assertEqual([(c["reward"], c["quantity"], c["runes"]) for c in data["combinations"]], WANTED)
        self.assertEqual((data["schema"], data["source"], data["read"]), (1, url("Runeshape_Combinations"), READ))
        self.assertIn("CC BY-NC-SA 3.0", data["source_note"])

    def test_nothing_else_of_the_page_is_kept(self):
        self.extracted()
        text = self.data_file.read_text(encoding="utf-8")
        for word in ("webp", "Level 12", "Lv70", "Economy", "Metadata/"):
            self.assertNotIn(word, text)

    def test_a_reward_the_table_lacks_stops_the_run(self):
        self.refused({"Uniques": TABS["Uniques"] + [entry("Unique Belt", ["Fire"])]}, "Unique Belt", "rewards.json")

    def test_a_rune_without_a_name_here_stops_the_run(self):
        self.refused({"Uniques": [entry("Unique Ring", ["Fire", "Glimmer"])]}, "Glimmer Rune", "Unique Ring")

    def test_a_tile_whose_title_and_link_differ_stops_the_run(self):
        self.refused({"Uniques": [entry("Unique Ring", [("Fire", None, "Cold_Rune")])]}, "Fire Rune", "Cold_Rune")

    def test_a_tile_without_a_title_stops_the_run(self):
        self.refused({"Uniques": [entry("Unique Ring", [("Fire", "")])]}, "Unique Ring", "no rune")

    def test_a_combination_without_runes_stops_the_run(self):
        self.refused({"Uniques": [entry("Unique Ring", [])]}, "Unique Ring", "no runes")

    def test_two_combinations_with_one_key_stop_the_run(self):
        self.refused({"Uniques": TABS["Uniques"] + [entry("Unique Ring", ["Fire"])]}, "Unique Ring", "twice")
        # Another quantity of one reward is another combination; two numbers the game does not show are not.
        self.refused({"Currency": TABS["Currency"] + [entry("3x Random Currency", ["Fire"])]},
                     "Random Currency", "twice")

    def test_a_run_that_stops_leaves_the_file_as_it_was(self):
        self.extracted()
        before = self.data_file.read_bytes()
        self.put({**TABS, "Uniques": [entry("Unique Ring", [])]})
        self.assertEqual(self.extract()[0], 1)
        self.assertEqual(self.data_file.read_bytes(), before)

    def test_a_cache_without_the_page_stops_the_run(self):
        (self.cache / rewards._file_name(rewards.LIST_SLUG)).unlink()
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        self.assertIn("no cached page", err)


class Compare(RunesTestCase):
    def test_a_file_that_is_what_the_page_says_agrees(self):
        self.extracted()
        code, out, err = self.compare()
        self.assertEqual(code, 0, err)
        self.assertIn("12 of 12 combinations agree with the cached page of " + READ, out)

    def test_a_changed_combination_is_named_and_fails(self):
        self.extracted()
        self.put({**TABS, "Uniques": [entry("Unique Ring", ["Fire"])]})
        code, out, _ = self.compare()
        self.assertEqual(code, 1)
        self.assertIn("Unique Ring: the file says Bait, the page Fire", out)
        self.assertIn("11 of 12", out)

    def test_a_file_of_another_day_fails(self):
        data = self.extracted()
        rewards.write_data(self.data_file, {**data, "read": "2026-12-27"})
        code, out, _ = self.compare()
        self.assertEqual(code, 1)
        self.assertIn("2026-12-27", out)

    def test_it_writes_nothing(self):
        self.extracted()
        before = self.data_file.read_bytes()
        self.put({**TABS, "Uniques": [entry("Unique Ring", ["Fire"])]})
        self.compare()
        self.assertEqual(self.data_file.read_bytes(), before)


class CheckCombinations(RunesTestCase):
    def setUp(self):
        super().setUp()
        self.data = self.extracted()
        self.kinds = runes.reward_kinds(self.rewards_file)

    def problems(self, change):
        data = copy.deepcopy(self.data)
        change(data, data["combinations"])
        return "; ".join(runes.check_combinations(data, self.kinds))

    def test_what_extract_writes_is_clean(self):
        self.assertEqual(self.problems(lambda data, rows: None), "")

    def test_each_rule(self):
        for word, change in {
            "no such reward": lambda d, rows: rows[0].update(reward="Moth Orb"),
            "words it without": lambda d, rows: rows[-1].update(quantity=1),
            "not a number": lambda d, rows: rows[0].update(quantity=None),
            "0 is not a number": lambda d, rows: rows[0].update(quantity=0),
            "True is not a number": lambda d, rows: rows[0].update(quantity=True),
            "no runes": lambda d, rows: rows[0].update(runes=[]),
            "'Glimmer' is no rune": lambda d, rows: rows[0].update(runes=["Glimmer"]),
            "there twice": lambda d, rows: rows.insert(0, rows[0]),
            "has no combination": lambda d, rows: rows.pop(0),
            "not sorted": lambda d, rows: rows.reverse(),
            "ISO date": lambda d, rows: d.update(read="28.12.2026"),
            "source_note": lambda d, rows: d.update(source_note="poe2db"),
            "the source": lambda d, rows: d.update(source="https://example.com/"),
            "schema is 2": lambda d, rows: d.update(schema=2),
            "keys are not": lambda d, rows: rows[0].update(level=70),
        }.items():
            with self.subTest(rule=word):
                self.assertIn(word, self.problems(change))


def guide(address="https://example.com/runes", says="likes it", read="2026-12-30", excerpt_only=False):
    return {"url": address, "says": says, "read": read, "excerpt_only": excerpt_only}


EXCERPT = guide("https://www.conquestcapped.com/runes", excerpt_only=True)


def rating(name, verdict="none", condition=None, reason=None, sources=(), short=None):
    return {"rune": name, "verdict": verdict, "condition": condition, "short_condition": short, "reason": reason,
            "sources": list(sources)}


class CheckRatings(unittest.TestCase):
    def problems(self, *rows, change=None):
        """The rules on a file whose rows are `none`, but for `rows`."""
        mine = {row["rune"]: row for row in rows}
        data = {"schema": 1, "note": "Ours.", "runes": [mine.get(name, rating(name)) for name in runes.RUNES]}
        if change:
            change(data["runes"])
        return "; ".join(runes.check_ratings(data))

    def test_every_verdict_can_be_written(self):
        self.assertEqual(self.problems(
            rating("Power", "take", None, "The best.", [guide(), EXCERPT]),
            rating("Death", "good", None, "Worth it.", [guide()]),
            rating("Bloodletting", "avoid_if", "leeching", "It may leech.", [guide()], "leech"),
            rating("Protective", "avoid_if", "ranged", "It may shield.", [guide()], "ranged"),
            rating("Toxic", "risky", None, "It may poison.", [guide()]),
            rating("Earth", sources=[guide()])), "")

    def test_one_row_for_each_rune(self):
        self.assertEqual(len(runes.RUNES), 34)
        self.assertIn("Adaptive has no row", self.problems(change=lambda rows: rows.pop(0)))
        self.assertIn("Adaptive has more than one row", self.problems(change=lambda rows: rows.insert(0, rows[0])))
        self.assertIn("'Glimmer' is no rune", self.problems(change=lambda rows: rows.append(rating("Glimmer"))))
        self.assertIn("not in order", self.problems(change=lambda rows: rows.reverse()))

    def test_each_rule_of_a_row(self):
        for word, row in {
            "is not one of": rating("Power", "great", None, "Good.", [guide()]),
            "'disputed' is not one of": rating("Power", "disputed", None, "Mixed.", [guide()]),
            "needs a condition": rating("Power", "avoid_if", None, "Bad.", [guide()], "ranged"),
            "a condition, a few words in lower case": rating("Power", "avoid_if", "Ranged", "Bad.", [guide()], "ranged"),
            "needs a short_condition": rating("Power", "avoid_if", "ranged", "Bad.", [guide()]),
            "a short_condition, a few words in lower case":
                rating("Power", "avoid_if", "ranged", "Bad.", [guide()], "Ranged"),
            "takes no condition": rating("Power", "take", "ranged", "Good.", [guide()]),
            "takes no short_condition": rating("Power", "take", None, "Good.", [guide()], "ranged"),
            "needs a reason": rating("Power", "take", None, None, [guide()]),
            "needs a source": rating("Power", "take", None, "Good.", []),
            "takes no reason": rating("Power", "none", None, "Good.", [guide()]),
            "not the address": rating("Power", "take", None, "Good.", [guide("example.com")]),
            "what it says": rating("Power", "take", None, "Good.", [guide(says="")]),
            "ISO date": rating("Power", "take", None, "Good.", [guide(read="yesterday")]),
            "a source's keys": rating("Power", "take", None, "Good.", [{"url": "https://example.com/a"}]),
        }.items():
            with self.subTest(rule=word):
                self.assertIn(word, self.problems(row))

    def test_a_guide_read_only_as_an_excerpt_is_marked(self):
        unmarked = {**EXCERPT, "excerpt_only": False}
        self.assertIn("excerpt_only", self.problems(rating("Power", "take", None, "Good.", [guide(), unmarked])))
        # Control: a guide that was read is not.
        self.assertIn("excerpt_only", self.problems(rating("Power", "take", None, "Good.", [guide(excerpt_only=True)])))

    def test_a_verdict_needs_a_guide_that_was_read(self):
        for reason in ("Good.", "Good, by a search excerpt."):
            self.assertIn("a source that was read itself", self.problems(rating("Power", "take", None, reason, [EXCERPT])))
        # Controls: one that was read beside it, and a rune without a verdict.
        self.assertEqual(self.problems(rating("Power", "take", None, "Good.", [EXCERPT, guide()])), "")
        self.assertEqual(self.problems(rating("Power", sources=[EXCERPT])), "")

    def test_a_reason_never_names_a_guide(self):
        for reason in ("One guide likes it.", "Guides like it."):
            self.assertIn("names a guide", self.problems(rating("Power", "take", None, reason, [guide()])))
        self.assertEqual(self.problems(rating("Power", "take", None, "The best.", [guide()])), "", "the control")


class Shipped(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.combinations = poe2db._read_data(runes.DEFAULT_DATA)[1]["combinations"]
        cls.ratings = {row["rune"]: row for row in poe2db._read_data(runes.DEFAULT_RATINGS)[1]["runes"]}

    def test_both_files_keep_their_rules(self):
        out = io.StringIO()
        self.assertEqual(runes.check(out=out), [], out.getvalue())

    def test_check_fails_on_a_file_that_is_missing(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(runes.main(["check", "--ratings", str(ROOT / "no-such-file.json")]), 1)

    def test_every_combination_is_there_and_every_rune_is_in_one(self):
        # A table cut short in both files would pass `check`; on 2026-12-28 the page held 324 combinations.
        self.assertGreaterEqual(len(self.combinations), 300)
        self.assertEqual({rune for c in self.combinations for rune in c["runes"]}, set(runes.RUNES))

    def test_lists_photographed_in_the_game_share_their_fixed_rune(self):
        """Ten rows of three lists, the shots `carried-one`, `carried-fixed` and `carried-two` of 2026-12-30.

        In each the game marks one rune as fixed, in the same slot of every row. That is what the pictures show,
        not a rule known of the game. `the_table_agrees_with_every_glyph_in_the_shots` in `eh-watch` checks more.
        """
        held = {(c["reward"], c["quantity"]): c["runes"] for c in self.combinations}
        for slot, rune, rows in (
                (3, "Sky", [("Perfect Orb of Transmutation", 1), ("Perfect Orb of Augmentation", 1),
                            ("Masterwork Rune", 1)]),
                (2, "Arcane", [("Lesser Jeweller's Orb", 1), ("Regal Orb", 3), ("Exalted Orb", 2)]),
                (1, "Cyclonic", [("Skill Level 20: Repulsion", None), ("Skill: Repulsion", None),
                                 ("Support: Concussive Runes", None), ("Verisium Pile", None)])):
            with self.subTest(rune=rune):
                self.assertEqual({held[row][slot - 1] for row in rows}, {rune})

    def test_the_verdicts_are_the_ones_agreed(self):
        by_verdict = {}
        for name, row in self.ratings.items():
            by_verdict.setdefault(row["verdict"], set()).add(name)
        self.assertEqual(by_verdict["take"], {"Opulent", "Power"})
        self.assertEqual(by_verdict["good"], {"Death", "Oath", "Soul", "Time"})
        self.assertEqual(by_verdict["risky"], {"Toxic", "Moon"})
        self.assertEqual(set(by_verdict), {"take", "good", "avoid_if", "risky", "none"})
        conditions = {name: (self.ratings[name]["condition"], self.ratings[name]["short_condition"])
                      for name in by_verdict["avoid_if"]}
        self.assertEqual(conditions, {
            "Protective": ("ranged", "ranged"), "Stone": ("physical", "physical"),
            "Bloodletting": ("leeching", "leech"), "Prismatic": ("elemental", "ele"),
            "Adaptive": ("one element", "one ele"), "Vision": ("cursing", "cursing"),
            "Ward": ("culling", "culling")})

    def test_a_rune_the_guides_differ_on_has_no_verdict_and_keeps_its_sources(self):
        for name in ("Bond", "Life", "Rebirth"):
            with self.subTest(rune=name):
                self.assertEqual(self.ratings[name]["verdict"], "none")
                self.assertGreaterEqual(len(self.ratings[name]["sources"]), 3)


if __name__ == "__main__":
    unittest.main()
