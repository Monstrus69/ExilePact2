"""Developer-only data tooling for the expedition helper.

`rewards` reads poe2db.tw's Runeshape Combinations page and the item pages it
links, and writes the app's checked data file,
`apps/expedition-helper/data/rewards.json`, from them. `runes` reads the runes
of each combination off the same cached page into `combinations.json`, and
holds that file and the hand-written `rune-ratings.json` to their rules. Nothing here ships to
players, and nothing here runs inside the app.
"""
