use app::jobs::FetchPrices;
use app::models::{PriceSnapshot, WatchedCoin};
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn fetching_prices_updates_each_coin_and_records_its_history(app: Application) -> laravel::Result<()> {
    let bitcoin = create!(WatchedCoin::factory() { coingecko_id: "bitcoin" }).await?;
    let pepe = create!(WatchedCoin::factory() { coingecko_id: "pepe" }).await?;
    // A raw body, because `json!` would round these numbers before the app sees them...
    let http = client::fake()
        .with(
            "simple/price*",
            r#"{
                "bitcoin": { "idr": 1987654321.123456789012, "idr_24h_change": -2.5 },
                "pepe": { "idr": 8.5e-7, "idr_24h_change": null }
            }"#,
        )
        .prevent_stray_requests();

    app.job(FetchPrices).await.assert_succeeded();

    let bitcoin = WatchedCoin::find_or_fail(bitcoin.id).await?;
    assert_eq!(bitcoin.last_price, "1987654321.123456789012".parse::<Decimal>()?);
    assert_eq!(bitcoin.price_change_24h, Some("-2.5".parse()?));

    let pepe = WatchedCoin::find_or_fail(pepe.id).await?;
    assert_eq!(pepe.last_price, "0.00000085".parse::<Decimal>()?);
    assert_eq!(pepe.price_change_24h, None);

    let snapshots = PriceSnapshot::all().await?;
    assert_eq!(snapshots.len(), 2);
    assert!(
        snapshots
            .iter()
            .all(|snapshot| Some(&snapshot.captured_at) == bitcoin.last_price_at.as_ref())
    );

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn an_empty_watchlist_makes_no_request(app: Application) {
    let http = client::fake();

    app.job(FetchPrices).await.assert_succeeded();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_coin_without_a_quote_is_left_unchanged(app: Application) -> laravel::Result<()> {
    let coin = create!(WatchedCoin::factory() { coingecko_id: "delisted" }).await?;
    let _http = client::fake().with("simple/price*", json!({}));

    app.job(FetchPrices).await.assert_succeeded();

    assert_eq!(WatchedCoin::find_or_fail(coin.id).await?.last_price, coin.last_price);
    app.assert_database_count("price_snapshots", 0).await;

    Ok(())
}

#[laravel::test]
async fn being_rate_limited_releases_the_job(app: Application) -> laravel::Result<()> {
    WatchedCoin::factory().create().await?;
    let _http = client::fake().with(
        "simple/price*",
        client::response().status(429).header("retry-after", "120"),
    );

    app.job(FetchPrices).await.assert_released_after(120.seconds());

    app.assert_database_count("price_snapshots", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_network_failure_fails_the_attempt_after_retrying(app: Application) -> laravel::Result<()> {
    WatchedCoin::factory().create().await?;
    let http = client::fake().with("simple/price*", client::failed_connection());

    app.job(FetchPrices).await.assert_failed();

    http.assert_sent_count(3);

    Ok(())
}

fn app_with_api_key() -> Application {
    app::testing::configure()
        .with_env("COINGECKO_API_KEY", "secret-key")
        .create()
}

#[laravel::test(app = app_with_api_key)]
async fn the_api_key_is_sent_as_a_header(app: Application) -> laravel::Result<()> {
    WatchedCoin::factory().create().await?;
    let http = client::fake().with("simple/price*", json!({}));

    app.job(FetchPrices).await.assert_succeeded();

    http.assert_sent(|request| {
        request.has_header("x-cg-demo-api-key", "secret-key") && !request.url().contains("secret-key")
    });

    Ok(())
}

fn app_without_api_key() -> Application {
    app::testing::configure().with_env("COINGECKO_API_KEY", "").create()
}

#[laravel::test(app = app_without_api_key)]
async fn no_key_header_is_sent_without_an_api_key(app: Application) -> laravel::Result<()> {
    WatchedCoin::factory().create().await?;
    let http = client::fake().with("simple/price*", json!({}));

    app.job(FetchPrices).await.assert_succeeded();

    http.assert_sent(|request| request.header("x-cg-demo-api-key").is_none());

    Ok(())
}
