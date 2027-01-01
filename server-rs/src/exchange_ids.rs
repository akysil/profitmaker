//! Other ids that saved accounts and widgets use for an exchange.

/// The ones requests may come with, and whether one names only the futures of the exchange.
pub const ALIASES: [(&str, &str, bool); 5] = [
    ("gateio", "gate", false),
    ("huobi", "htx", false),
    ("binanceusdm", "binance", true),
    ("krakenfutures", "kraken", true),
    ("kucoinfutures", "kucoin", true),
];

/// Ids of accounts only: nothing here is served under them.
const OF_ACCOUNTS: [(&str, &str, bool); 2] =
    [("binancecoinm", "binance", true), ("coinbaseadvanced", "coinbase", false)];

fn resolve(id: &str, include_futures: bool) -> String {
    let id = id.trim().to_lowercase();
    ALIASES
        .into_iter()
        .chain(OF_ACCOUNTS)
        .find(|(alias, _, futures)| *alias == id && (include_futures || !futures))
        .map_or(id, |(_, id, _)| id.to_owned())
}

/// The ccxt id, where a futures exchange can have credentials of its own.
pub fn canonical_exchange_id(id: &str) -> String {
    resolve(id, false)
}

/// Whether two ids name one exchange, whatever the spelling and the market.
pub fn same_exchange(a: &str, b: &str) -> bool {
    resolve(a, true) == resolve(b, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_one_exchange_are_the_same() {
        for (a, b) in [
            ("binance", "Binance "),
            ("gateio", "gate"),
            ("huobi", "htx"),
            ("coinbase", "coinbaseadvanced"),
            ("binancecoinm", "binanceusdm"),
            ("kraken", "krakenfutures"),
            ("kucoinfutures", "kucoin"),
        ] {
            assert!(same_exchange(a, b), "{a} and {b}");
        }
        for (a, b) in [("binance", "bybit"), ("binance", "binanceus"), ("okx", "okxus"), ("gate", "gemini")] {
            assert!(!same_exchange(a, b), "{a} and {b}");
        }
    }
}
