use std::collections::HashMap;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::watchlist;
use crate::models::{PriceSnapshot, WatchedCoin};
use crate::services::coingecko::{self, Quote};

#[laravel::input]
#[validate(authenticated)]
pub struct NewWatchedCoin {
    #[transform(lowercase)]
    #[validate(
        required,
        max_length(100),
        unique(WatchedCoin::coingecko_id).message("You're already watching this coin."),
        label = "CoinGecko ID",
    )]
    coingecko_id: String,
}

#[derive(Serialize)]
struct CoinRow {
    id: u64,
    coingecko_id: String,
    symbol: String,
    name: String,
    last_price: Decimal,
    price_change_24h: Option<Decimal>,
    last_price_at: Option<Timestamp>,
    sparkline: Vec<Decimal>,
}

#[laravel::auth::page(home)]
pub async fn index() -> Page {
    head::merge(Head::new().title("Watchlist"));

    inertia::render("Watchlist/Index", props! { coins => inertia::defer(coin_rows) })
}

pub async fn store(Valid(input): Valid<NewWatchedCoin>) -> laravel::Result<Redirect> {
    let market = match coingecko::market(&input.coingecko_id).await {
        Ok(Some(market)) => market,
        Ok(None) => invalid!(coingecko_id => "CoinGecko has no coin with this ID."),
        Err(error) => {
            tracing::warn!(%error, "Couldn't look up a coin on CoinGecko");
            inertia::flash("error", "Couldn't reach CoinGecko.")?;
            invalid!(coingecko_id => "Couldn't reach CoinGecko. Please try again in a moment.");
        }
    };
    let Some(price) = market.current_price else {
        invalid!(coingecko_id => "CoinGecko has no IDR price for this coin.");
    };

    let quotes = HashMap::from([(
        market.id.clone(),
        Quote {
            price: Some(price.clone()),
            change_24h: market.price_change_percentage_24h,
        },
    )]);

    db::transaction(async |_| {
        create!(WatchedCoin {
            coingecko_id: market.id.clone(),
            symbol: market.symbol.clone(),
            name: market.name.clone(),
            last_price: price.clone(),
        })
        .await?;

        watchlist::record_prices(&quotes).await
    })
    .await?;

    inertia::flash("toast", format!("Added {}.", market.name))?;

    Ok(redirect!(index))
}

pub async fn destroy(watched_coin: WatchedCoin) -> laravel::Result<Redirect> {
    let name = watched_coin.name.clone();

    watched_coin.delete().await?;
    inertia::flash("toast", format!("Removed {name}."))?;

    Ok(redirect!(index))
}

async fn coin_rows() -> laravel::Result<Vec<CoinRow>> {
    let mut history = last_day_of_prices().await?;
    let coins = WatchedCoin::query().order_by(WatchedCoin::name).get().await?;

    Ok(coins
        .into_iter()
        .map(|coin| CoinRow {
            sparkline: history.remove(&coin.id).unwrap_or_default(),
            id: coin.id,
            coingecko_id: coin.coingecko_id,
            symbol: coin.symbol,
            name: coin.name,
            last_price: coin.last_price,
            price_change_24h: coin.price_change_24h,
            last_price_at: coin.last_price_at,
        })
        .collect())
}

// One query for every coin, since loading the relationship would pull 30 days of history...
async fn last_day_of_prices() -> laravel::Result<HashMap<u64, Vec<Decimal>>> {
    let snapshots = PriceSnapshot::query()
        .filter(PriceSnapshot::captured_at.ge(laravel::now().minus(24.hours())))
        .order_by(PriceSnapshot::captured_at)
        .get()
        .await?;

    let mut history: HashMap<u64, Vec<Decimal>> = HashMap::new();
    for snapshot in snapshots {
        history
            .entry(snapshot.watched_coin_id)
            .or_default()
            .push(snapshot.price);
    }

    Ok(history)
}
