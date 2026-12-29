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
}

/// The shots in the list's order.
pub fn shots() -> Vec<Shot> {
    let mut shots: Vec<Shot> = Vec::new();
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
            });
            continue;
        }
        let shot = shots.last_mut().expect("a shot before its boxes");
        let yes = |word: &str| match word {
            "yes" => true,
            "no" => false,
            other => panic!("tests/shots.txt: neither yes nor no: {other}"),
        };
        match words[0] {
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
            }),
            other => panic!("tests/shots.txt: unknown line {other}"),
        }
    }
    shots
}
