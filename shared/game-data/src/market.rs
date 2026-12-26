//! Prices are whole crystals per item. Only completed public sales contribute.
pub const WINDOW_SECONDS: i64 = 7 * 24 * 60 * 60;

#[derive(Clone, Copy, Debug)]
pub struct Sale<'a> {
    pub item: &'a str,
    pub unit_price: i64,
    pub sold_at: i64,
}

pub fn trade_band(item: &str, now: i64, sales: &[Sale<'_>]) -> Option<(i64, i64)> {
    let mut prices: Vec<i64> = sales
        .iter()
        .filter(|s| {
            s.item == item
                && s.unit_price > 0
                && (now.saturating_sub(WINDOW_SECONDS)..=now).contains(&s.sold_at)
        })
        .map(|s| s.unit_price)
        .collect();
    if prices.is_empty() {
        return None;
    }
    prices.sort_unstable();
    let twice_median =
        i128::from(prices[(prices.len() - 1) / 2]) + i128::from(prices[prices.len() / 2]);
    // Round inwards, so neither endpoint ever exceeds the allowed 20%.
    let low = (2 * twice_median + 4) / 5;
    let high = (3 * twice_median / 5).min(i128::from(i64::MAX));
    (low <= high).then_some((low as i64, high as i64))
}

pub fn allowed_trade(
    seller_clan: Option<&str>,
    buyer_clan: Option<&str>,
    unit_price: i64,
    band: Option<(i64, i64)>,
) -> bool {
    seller_clan.is_some_and(|id| !id.is_empty())
        && seller_clan == buyer_clan
        && band.is_some_and(|(min, max)| (min..=max).contains(&unit_price))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_recent_sales_of_the_same_item_count() {
        let now = 900000;
        let sale = |unit_price, sold_at| Sale {
            item: "potion",
            unit_price,
            sold_at,
        };
        let sales = [
            sale(12, now),
            sale(8, now - WINDOW_SECONDS),
            sale(100, now + 1),
            sale(1, now - WINDOW_SECONDS - 1),
            Sale {
                item: "ore",
                ..sale(90, now)
            },
        ];
        let band = trade_band("potion", now, &sales);
        assert_eq!(band, Some((8, 12)));
        for p in [8, 10, 12] {
            assert!(allowed_trade(Some("a"), Some("a"), p, band));
        }
        for p in [7, 13] {
            assert!(!allowed_trade(Some("a"), Some("a"), p, band));
        }
        assert!(!allowed_trade(None, None, 10, band));
        assert!(!allowed_trade(Some("a"), Some("b"), 10, band));
        assert!(!allowed_trade(Some("a"), Some("a"), 10, None));
        assert_eq!(
            trade_band("potion", now, &[sale(11, now), sale(10, now)]),
            Some((9, 12))
        );
        assert_eq!(
            trade_band("potion", now, &[sale(i64::MAX, now)]).unwrap().1,
            i64::MAX
        );
        assert_eq!(trade_band("missing", now, &sales), None);
    }
}
