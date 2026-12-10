use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};

use crate::models::{PriceSnapshot, WatchedCoin};
use crate::services::coingecko::Quote;

/// Save each quoted coin's new price and add it to the coin's history.
pub async fn record_prices(quotes: &HashMap<String, Quote>) -> laravel::Result<()> {
    let captured_at = laravel::now();

    db::transaction(async |_| {
        for mut coin in WatchedCoin::all().await? {
            let Some(quote) = quotes.get(&coin.coingecko_id) else {
                continue;
            };
            let Some(price) = &quote.price else {
                continue;
            };

            update!(coin {
                last_price: price.clone(),
                price_change_24h: quote.change_24h.clone(),
                last_price_at: captured_at.clone(),
            })
            .await?;

            create!(PriceSnapshot {
                watched_coin_id: coin.id,
                price: price.clone(),
                captured_at: captured_at.clone(),
            })
            .await?;
        }

        Ok(())
    })
    .await
}
