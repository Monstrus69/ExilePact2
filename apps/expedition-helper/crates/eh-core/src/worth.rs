//! What a row is worth, how an amount is written, and which row may be called
//! the best (`docs/expedition-helper/ui-design.md` § "What a label says" to
//! § "Before the prices, and without them").
//!
//! A row's value is the price of one times its quantity, in Exalted Orbs, by
//! `ep-prices`' rule. It is written in Divine Orbs from one Divine Orb up.
//!
//! **The bare claim is for one case**: every row of the list was seen, every
//! row read and every row has a price ([`Mark::certain`]). Anything less gives
//! the dearest row a qualified mark, and [`Ranking`] says what is missing.

use ep_prices::PriceTable;

use crate::memory::End;
use crate::rewards::Kind;
use crate::row::RowRead;

/// How every value under a tenth of an Exalted Orb is written.
pub const UNDER_A_TENTH: &str = "under 0.1 Exalted";

/// What one row is worth, or why the app cannot say.
#[derive(Debug, Clone, PartialEq)]
pub enum Worth {
    Value {
        /// The price of one, in Exalted Orbs.
        each: f64,
        /// The whole row's, in Exalted Orbs.
        exalted: f64,
        /// The same as it is written: `1.25 Divine`.
        amount: String,
        /// Its price stands on fewer than `ep_prices::THIN_BELOW` traded.
        few_trades: bool,
    },
    /// The reward names no one item.
    DependsOnTheItem,
    /// The hour's answer gives no price for it.
    NotInTheHour,
    /// The app's data has no id for it.
    NotInTheData,
    /// It has an id, and there are no prices to look in.
    NoPrices,
    /// The row or its quantity did not read.
    Unread,
}

impl Worth {
    /// Of `row`, by the prices of one hour and league; `None` for them while
    /// there are none.
    pub fn of(row: Option<&RowRead<'_>>, prices: Option<&PriceTable>) -> Worth {
        let Some(row) = row else {
            return Worth::Unread;
        };
        let Some(id) = row.reward.id.as_deref() else {
            return match row.reward.kind {
                Kind::Unique | Kind::Random => Worth::DependsOnTheItem,
                Kind::Item | Kind::Gem | Kind::Quest => Worth::NotInTheData,
            };
        };
        let Some(prices) = prices else {
            return Worth::NoPrices;
        };
        let price = prices.items.get(id);
        let Some((price, each)) = price.and_then(|p| Some((p, p.price?))) else {
            return Worth::NotInTheHour;
        };
        // `read_row` leaves no such row without one, and it is never one.
        let Some(quantity) = row.quantity else {
            return Worth::Unread;
        };
        let exalted = each * f64::from(quantity);
        Worth::Value {
            each,
            exalted,
            amount: amount_words(exalted, prices.divine_rate),
            few_trades: price.thin,
        }
    }

    /// Its amount, when it has a value.
    pub fn amount(&self) -> Option<&str> {
        match self {
            Worth::Value { amount, .. } => Some(amount),
            _ => None,
        }
    }

    fn exalted(&self) -> Option<f64> {
        match self {
            Worth::Value { exalted, .. } => Some(*exalted),
            _ => None,
        }
    }
}

/// An amount as every label and line writes it. The unit is chosen from the
/// exact value, then the number is rounded; without a rate for the Divine Orb
/// everything stays in Exalted Orbs.
pub fn amount_words(exalted: f64, divine_rate: Option<f64>) -> String {
    let written = |n: f64, decimals: usize, unit: &str| {
        let number = format!("{n:.decimals$}");
        let number = match number.contains('.') {
            true => number.trim_end_matches('0').trim_end_matches('.'),
            false => &number,
        };
        format!("{number} {unit}")
    };
    match divine_rate {
        Some(rate) if rate > 0.0 && exalted >= rate => {
            let divine = exalted / rate;
            let decimals = match divine {
                d if d < 10.0 => 2,
                d if d < 100.0 => 1,
                _ => 0,
            };
            written(divine, decimals, "Divine")
        }
        _ if exalted < 0.1 => UNDER_A_TENTH.to_string(),
        _ if exalted < 10.0 => written(exalted, 1, "Exalted"),
        _ => written(exalted, 0, "Exalted"),
    }
}

/// What the dearest rows may be called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    /// Every row was seen, read and priced: the one case for a plain "best".
    pub certain: bool,
    /// More than one row shows the highest amount.
    pub shared: bool,
}

/// Which rows of a list are worth the most, and what is not known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranking {
    /// The rows with the highest amount, counted from 0; none when no row has
    /// a value.
    pub dearest: Vec<usize>,
    /// `None` when no row has a value, and for the one row of a list, which
    /// has nothing to be better than.
    pub mark: Option<Mark>,
    /// Rows that read and have no value.
    pub unpriced: usize,
    /// Rows that did not read.
    pub unread: usize,
    /// Whether every row was seen: [`End::Reached`] when they were.
    pub rest: End,
}

impl Ranking {
    /// Of `rows`, a list's rows in order, with whether there are others.
    ///
    /// The row with the highest value leads, and every row that shows the same
    /// amount shares its place: a difference no label can show is none.
    pub fn of(rows: &[Worth], rest: End) -> Ranking {
        let count = |of: fn(&Worth) -> bool| rows.iter().filter(|w| of(w)).count();
        let unread = count(|w| *w == Worth::Unread);
        let unpriced = count(|w| w.amount().is_none()) - unread;
        let highest = rows
            .iter()
            .filter(|w| w.exalted().is_some())
            .max_by(|a, b| {
                a.exalted()
                    .unwrap_or(0.0)
                    .total_cmp(&b.exalted().unwrap_or(0.0))
            })
            .and_then(Worth::amount);
        let dearest: Vec<usize> = match highest {
            Some(_) => (0..rows.len())
                .filter(|k| rows[*k].amount() == highest)
                .collect(),
            None => Vec::new(),
        };
        let all_seen = rest == End::Reached;
        let mark = Mark {
            certain: unpriced == 0 && unread == 0 && all_seen,
            shared: dearest.len() > 1,
        };
        let has_a_mark = !dearest.is_empty() && !(rows.len() == 1 && all_seen);
        Ranking {
            dearest,
            mark: has_a_mark.then_some(mark),
            unpriced,
            unread,
            rest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::read_row;
    use crate::Rewards;
    use ep_prices::{ItemPrice, NoPrice};

    /// A league with a Divine Orb at 400 and these prices of one.
    fn prices(of: &[(&str, f64)]) -> PriceTable {
        let table = Rewards::shipped();
        let id = |name: &str| table.named(name).unwrap().id.clone().unwrap();
        let priced = |price: f64| ItemPrice {
            price: Some(price),
            traded: Some(50),
            thin: false,
            reason: None,
        };
        PriceTable {
            markets: 9,
            traded_markets: 9,
            chaos_rate: None,
            divine_rate: Some(400.0),
            items: of.iter().map(|(name, p)| (id(name), priced(*p))).collect(),
        }
    }

    fn worth(text: &str, prices: &PriceTable) -> Worth {
        Worth::of(read_row(Rewards::shipped(), text).as_ref(), Some(prices))
    }

    fn usual() -> PriceTable {
        prices(&[
            ("Divine Orb", 400.0),
            ("Swift Alloy", 9.0),
            ("Runic Alloy", 22.5),
            ("Orb of Alchemy", 0.4),
            ("Aldur's Saga", 500.0),
            ("Perfect Exalted Orb", 500.0004),
        ])
    }

    fn rank(texts: &[&str], rest: End) -> Ranking {
        let prices = usual();
        let rows: Vec<Worth> = texts.iter().map(|t| worth(t, &prices)).collect();
        Ranking::of(&rows, rest)
    }

    const CERTAIN: Option<Mark> = Some(Mark {
        certain: true,
        shared: false,
    });
    const QUALIFIED: Option<Mark> = Some(Mark {
        certain: false,
        shared: false,
    });

    #[test]
    fn the_value_is_price_times_quantity() {
        let value = |text: &str| match worth(text, &usual()) {
            Worth::Value {
                each,
                exalted,
                amount,
                few_trades: false,
            } => (each, exalted, amount),
            other => panic!("{text}: {other:?}"),
        };
        assert_eq!(value("1x Swift Alloy"), (9.0, 9.0, "9 Exalted".to_string()));
        assert_eq!(
            value("2x Runic Alloy"),
            (22.5, 45.0, "45 Exalted".to_string())
        );
        assert_eq!(
            value("lOx Divine Orb"),
            (400.0, 4000.0, "10 Divine".to_string())
        );

        // Few trades weaken a value and take nothing from it.
        let mut thin = usual();
        for item in thin.items.values_mut() {
            item.thin = true;
        }
        assert!(matches!(
            worth("2x Runic Alloy", &thin),
            Worth::Value { exalted, few_trades: true, .. } if exalted == 45.0
        ));
    }

    #[test]
    fn a_row_without_a_value_says_why() {
        let mut prices = usual();
        let alloy = Rewards::shipped().named("Runic Alloy").unwrap().id.clone();
        prices.items.insert(
            alloy.unwrap(),
            ItemPrice {
                price: None,
                traded: Some(0),
                thin: false,
                reason: Some(NoPrice::NoRate),
            },
        );
        for (text, why) in [
            ("Unique Ring", Worth::DependsOnTheItem),
            ("Random Currency", Worth::DependsOnTheItem),
            ("Skill: Leylines", Worth::NotInTheData),
            ("1x Medved's Boon", Worth::NotInTheData),
            ("1x Uncut Skill Gem", Worth::NotInTheData),
            ("Uncut Skill Gem", Worth::NotInTheData),
            // Traded against nothing with a rate, and not listed at all.
            ("2x Runic Alloy", Worth::NotInTheHour),
            ("1x Vision Rune", Worth::NotInTheHour),
            ("Swift Alloy", Worth::Unread),
        ] {
            assert_eq!(worth(text, &prices), why, "{text}");
            // Without prices a row that could have one waits for them, and the
            // others keep their own reason.
            let row = read_row(Rewards::shipped(), text);
            let waits = if why == Worth::NotInTheHour {
                Worth::NoPrices
            } else {
                why
            };
            assert_eq!(Worth::of(row.as_ref(), None), waits, "{text}");
        }
    }

    #[test]
    fn an_amount_is_written_as_the_design_says() {
        for (exalted, want) in [
            (0.0999, "under 0.1 Exalted"),
            (0.1, "0.1 Exalted"),
            (0.4, "0.4 Exalted"),
            (9.0, "9 Exalted"),
            (9.96, "10 Exalted"),
            (10.4, "10 Exalted"),
            (45.0, "45 Exalted"),
            (100.0, "100 Exalted"),
            (399.9, "400 Exalted"),
            (400.0, "1 Divine"),
            (500.0, "1.25 Divine"),
            (4000.0, "10 Divine"),
            (5000.0, "12.5 Divine"),
            (56000.0, "140 Divine"),
        ] {
            assert_eq!(amount_words(exalted, Some(400.0)), want, "{exalted}");
        }
        // An hour without a price for the Divine Orb.
        assert_eq!(amount_words(12500.0, None), "12500 Exalted");
    }

    #[test]
    fn best_alone_needs_every_row_priced_and_seen() {
        let rows = ["1x Swift Alloy", "10x Divine Orb", "2x Runic Alloy"];
        let whole = rank(&rows, End::Reached);
        assert_eq!((whole.dearest, whole.mark), (vec![1], CERTAIN));
        assert_eq!((whole.unpriced, whole.unread), (0, 0));
        // Rows that are, or may be, further on.
        for rest in [End::MoreRows, End::Unknown] {
            let part = rank(&rows, rest);
            assert_eq!((part.dearest, part.mark), (vec![1], QUALIFIED), "{rest:?}");
        }
    }

    #[test]
    fn an_unpriced_row_qualifies_the_best() {
        for unpriced in ["Unique Ring", "1x Vision Rune", "Skill: Leylines"] {
            let r = rank(
                &["2x Runic Alloy", unpriced, "1x Swift Alloy"],
                End::Reached,
            );
            assert_eq!((r.dearest, r.mark), (vec![0], QUALIFIED), "{unpriced}");
            assert_eq!((r.unpriced, r.unread), (1, 0), "{unpriced}");
        }
    }

    #[test]
    fn an_unread_row_qualifies_the_best() {
        let r = rank(
            &["2x Runic Alloy", "Swift Alloy", "1x Swift Alloy"],
            End::Reached,
        );
        assert_eq!((r.dearest, r.mark), (vec![0], QUALIFIED));
        assert_eq!((r.unpriced, r.unread), (0, 1));
    }

    #[test]
    fn equal_values_share_the_tag() {
        // 500 and 500.0004: equal as written, whichever stands first.
        let equal = [
            "1x Aldur's Saga",
            "1x Swift Alloy",
            "1x Perfect Exalted Orb",
        ];
        let r = rank(&equal, End::Reached);
        assert_eq!(r.dearest, [0, 2]);
        assert_eq!(
            r.mark,
            Some(Mark {
                certain: true,
                shared: true
            })
        );
        let r = rank(&equal, End::MoreRows);
        assert_eq!(
            r.mark,
            Some(Mark {
                certain: false,
                shared: true
            })
        );
    }

    #[test]
    fn a_single_row_has_no_tag() {
        let r = rank(&["2x Runic Alloy"], End::Reached);
        assert_eq!((r.dearest, r.mark), (vec![0], None));
        // One row seen of a list that may have more is not one row in all.
        assert_eq!(rank(&["2x Runic Alloy"], End::Unknown).mark, QUALIFIED);
        // Two rows are enough for one.
        assert_eq!(
            rank(&["2x Runic Alloy", "1x Swift Alloy"], End::Reached).mark,
            CERTAIN
        );
    }

    #[test]
    fn no_price_at_all_names_no_best() {
        let r = rank(
            &["Unique Ring", "1x Vision Rune", "Swift Alloy"],
            End::Reached,
        );
        assert_eq!((r.dearest.len(), r.mark), (0, None));
        assert_eq!((r.unpriced, r.unread), (2, 1));
        let none = Ranking::of(&[], End::Reached);
        assert_eq!((none.dearest.len(), none.mark), (0, None));
    }
}
