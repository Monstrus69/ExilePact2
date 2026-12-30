//! `tests/shots.txt`, the list of the owner's screenshots, read for tests: the
//! ones over the images themselves and any that need real places without a
//! picture.

#![allow(dead_code)]

use eh_watch::{ClientSize, PixelRect};

const LIST: &str = include_str!("../shots.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// A Remnant's list is open.
    Open,
    /// The hideout's Runeshape Tome: the same rows, no list for this app.
    Tome,
    Other,
}

#[derive(Clone, Debug)]
pub struct RowAt {
    pub rect: PixelRect,
    pub whole: bool,
    /// As transcribed; `None` where no name shows.
    pub text: Option<String>,
    /// How many tiles a whole row has; 0 for a cut one.
    pub runes: usize,
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub file: String,
    pub state: State,
    pub size: ClientSize,
    pub panel: Option<PixelRect>,
    pub list: Option<PixelRect>,
    /// Whether rows are hidden above and below.
    pub hidden: (bool, bool),
    pub rows: Vec<RowAt>,
    pub tooltip: Option<PixelRect>,
    /// The slot, from 0, of the runes with blue corners.
    pub fixed: Option<usize>,
    /// The slots of the runes in a gold frame, where a row is long enough.
    pub gold: Vec<usize>,
}

impl Shot {
    /// Whether each tile of a row has the gold frame and the blue corners.
    pub fn marks(&self, row: &RowAt) -> Vec<(bool, bool)> {
        let marks = |slot| (self.gold.contains(&slot), self.fixed == Some(slot));
        (0..row.runes).map(marks).collect()
    }
}

/// The shots in the list's order.
pub fn shots() -> Vec<Shot> {
    let mut shots: Vec<Shot> = Vec::new();
    let mut runes: Vec<usize> = Vec::new();
    for line in LIST.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let number = |k: usize| -> i32 {
            let word = words.get(k).and_then(|w| w.parse().ok());
            word.unwrap_or_else(|| panic!("tests/shots.txt: no number {k} in: {line}"))
        };
        let rect = || PixelRect::new(number(1), number(2), number(3), number(4));
        if words[0] == "shot" {
            shots.push(Shot {
                file: words[1].to_string(),
                state: match words[2] {
                    "open" => State::Open,
                    "tome" => State::Tome,
                    "other" => State::Other,
                    other => panic!("tests/shots.txt: unknown state {other}"),
                },
                size: ClientSize {
                    width: number(3).unsigned_abs(),
                    height: number(4).unsigned_abs(),
                },
                panel: None,
                list: None,
                hidden: (false, false),
                rows: Vec::new(),
                tooltip: None,
                fixed: None,
                gold: Vec::new(),
            });
            runes.clear();
            continue;
        }
        let shot = shots.last_mut().expect("a shot before its boxes");
        let yes = |word: &str| match word {
            "yes" => true,
            "no" => false,
            other => panic!("tests/shots.txt: neither yes nor no: {other}"),
        };
        // Counted from 1 in the file.
        let slots = || (1..words.len()).map(|k| number(k) as usize - 1).collect();
        match words[0] {
            "fixed" => shot.fixed = Some(number(1) as usize - 1),
            "gold" => shot.gold = slots(),
            // Top to bottom; the rows below take theirs from the end.
            "runes" => runes = (1..words.len()).rev().map(|k| number(k) as usize).collect(),
            "panel" => shot.panel = Some(rect()),
            "list" => shot.list = Some(rect()),
            "tooltip" => shot.tooltip = Some(rect()),
            "hidden" => shot.hidden = (yes(words[1]), yes(words[2])),
            "row" => shot.rows.push(RowAt {
                rect: rect(),
                whole: match words[5] {
                    "whole" => true,
                    "cut" => false,
                    other => panic!("tests/shots.txt: neither whole nor cut: {other}"),
                },
                text: (words[6] != "-").then(|| words[6..].join(" ")),
                runes: match words[5] {
                    "whole" => runes.pop().unwrap_or_else(|| {
                        panic!("tests/shots.txt: no count of runes for: {line}")
                    }),
                    _ => 0,
                },
            }),
            other => panic!("tests/shots.txt: unknown line {other}"),
        }
    }
    shots
}
