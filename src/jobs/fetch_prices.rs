use laravel::http::client::{Error, Response};
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use laravel::time::Span;

use crate::actions::watchlist;
use crate::models::WatchedCoin;
use crate::services::coingecko;

#[derive(Queueable)]
pub struct FetchPrices;

#[job(tries = 4, backoff = [30.seconds(), 2.minutes(), 5.minutes()], timeout = 1.minutes())]
impl FetchPrices {
    pub async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        let ids: Vec<String> = WatchedCoin::all()
            .await?
            .into_iter()
            .map(|coin| coin.coingecko_id)
            .collect();

        if ids.is_empty() {
            return Ok(());
        }

        match coingecko::prices(&ids).await {
            Ok(quotes) => watchlist::record_prices(&quotes).await,
            Err(Error::Status(response)) if response.status() == 429 => {
                attempt.release(retry_after(&response));
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    }
}

fn retry_after(response: &Response) -> Span {
    let seconds = response
        .header("retry-after")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(60);

    seconds.clamp(1, 3600).seconds()
}
