use std::collections::HashMap;

use laravel::http::client::{self, Backoff, Error, PendingRequest};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::config::services::CoinGecko;

#[derive(Deserialize)]
pub struct Market {
    pub id: String,
    pub symbol: String,
    pub name: String,
    #[serde(default, deserialize_with = "exact")]
    pub current_price: Option<Decimal>,
    #[serde(default, deserialize_with = "exact")]
    pub price_change_percentage_24h: Option<Decimal>,
}

#[derive(Deserialize)]
pub struct Quote {
    #[serde(rename = "idr", default, deserialize_with = "exact")]
    pub price: Option<Decimal>,
    #[serde(rename = "idr_24h_change", default, deserialize_with = "exact")]
    pub change_24h: Option<Decimal>,
}

/// Look up one coin, returning `None` when CoinGecko doesn't know the id.
pub async fn market(id: &str) -> Result<Option<Market>, Error> {
    let markets: Vec<Market> = request()
        .get("/coins/markets")
        .query([("vs_currency", "idr"), ("ids", id)])
        .await?
        .json()?;

    // The API reads commas as a list, so only an exact match counts...
    Ok(markets.into_iter().find(|market| market.id == id))
}

/// Fetch the current prices of many coins in one request, keyed by CoinGecko id.
pub async fn prices(ids: &[String]) -> Result<HashMap<String, Quote>, Error> {
    request()
        .get("/simple/price")
        .query([
            ("ids", ids.join(",").as_str()),
            ("vs_currencies", "idr"),
            ("include_24hr_change", "true"),
        ])
        .await?
        .json()
}

fn request() -> PendingRequest {
    let config = laravel::config();
    let coingecko = config.section::<CoinGecko>();

    let request = client::base_url(&coingecko.base_url)
        .accept_json()
        .timeout(5.seconds())
        .total_timeout(15.seconds())
        .retry(3, Backoff::exponential(500.milliseconds()))
        .retry_when(|error, _| is_temporary(error));

    match &coingecko.api_key {
        Some(key) if !key.is_empty() => request.header("x-cg-demo-api-key", key),
        _ => request,
    }
}

fn is_temporary(error: &Error) -> bool {
    match error {
        Error::Connection(_) => true,
        Error::Status(response) => response.status() == 429 || response.server_error(),
        _ => false,
    }
}

// Reads the number's text, because serde would pass it through an `f64` and lose digits...
fn exact<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Decimal>, D::Error> {
    Option::<Box<RawValue>>::deserialize(deserializer)?
        .map(|number| number.get().parse().map_err(D::Error::custom))
        .transpose()
}
