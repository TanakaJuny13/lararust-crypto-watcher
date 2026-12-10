mod inspire;

use laravel::config::Config;
use laravel::prelude::*;
use laravel::schedule::{self, Schedule};
use laravel::time::Dates;

use crate::config::services::CoinGecko;
use crate::jobs::FetchPrices;
use crate::models::PriceSnapshot;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    let minutes = config.section::<CoinGecko>().refresh_minutes.clamp(1, 59);

    schedule.job(FetchPrices).cron(format!("*/{minutes} * * * *"));
    schedule.call(prune_snapshots).daily();
}

/// Delete price history older than 30 days.
pub async fn prune_snapshots() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(30.days());

    PriceSnapshot::query()
        .filter(PriceSnapshot::captured_at.lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
