use app::models::{PriceSnapshot, User, WatchedCoin};
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Dates;

const BITCOIN: &str = r#"[{
    "id": "bitcoin",
    "symbol": "btc",
    "name": "Bitcoin",
    "current_price": 875445225,
    "price_change_percentage_24h": -1.21713
}]"#;

fn coingecko_returns(markets: &str) -> HttpFake {
    client::fake().with("coins/markets*", markets).prevent_stray_requests()
}

#[laravel::test]
async fn adding_a_coin_stores_it_with_its_first_price(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = coingecko_returns(BITCOIN);

    app.post("/watchlist")
        .acting_as(&user)
        .form([("coingecko_id", "Bitcoin")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Watchlist/Index")
        .flash("toast", "Added Bitcoin.");

    app.assert_database_has(
        "watched_coins",
        json!({
            "coingecko_id": "bitcoin",
            "symbol": "btc",
            "name": "Bitcoin",
            "last_price": "875445225",
            "price_change_24h": "-1.21713",
        }),
    )
    .await;
    app.assert_database_count("price_snapshots", 1).await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_id_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = coingecko_returns("[]");

    app.post("/watchlist")
        .acting_as(&user)
        .form([("coingecko_id", "not-a-coin")])
        .await
        .assert_invalid_messages(&[("coingecko_id", "no coin with this ID")]);

    app.assert_database_count("watched_coins", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_coin_cannot_be_added_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(WatchedCoin::factory() { coingecko_id: "bitcoin" }).await?;
    let http = client::fake();

    app.post("/watchlist")
        .acting_as(&user)
        .form([("coingecko_id", "BITCOIN")])
        .await
        .assert_invalid_messages(&[("coingecko_id", "already watching")]);

    app.assert_database_count("watched_coins", 1).await;
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_unreachable_coingecko_shows_a_form_error(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake().with("coins/markets*", client::failed_connection());

    app.post("/watchlist")
        .acting_as(&user)
        .form([("coingecko_id", "bitcoin")])
        .await
        .assert_invalid_messages(&[("coingecko_id", "try again")]);
    app.post("/watchlist")
        .acting_as(&user)
        .from("/watchlist")
        .form([("coingecko_id", "bitcoin")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("error", "Couldn't reach CoinGecko.");

    app.assert_database_count("watched_coins", 0).await;

    Ok(())
}

#[laravel::test]
async fn adding_coins_is_rate_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = coingecko_returns("[]");
    let attempt = || {
        app.post("/watchlist")
            .acting_as(&user)
            .form([("coingecko_id", "not-a-coin")])
    };

    for _ in 0..10 {
        attempt().await.assert_invalid(&["coingecko_id"]);
    }

    attempt().await.assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn removing_a_coin_deletes_its_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let snapshot = PriceSnapshot::factory().create().await?;
    let coin = WatchedCoin::find_or_fail(snapshot.watched_coin_id).await?;

    app.delete(format!("/watchlist/{}", coin.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/watchlist");

    app.assert_model_missing(&coin).await;
    app.assert_database_count("price_snapshots", 0).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_or_change_the_watchlist(app: Application) -> laravel::Result<()> {
    let coin = WatchedCoin::factory().create().await?;
    let http = client::fake();

    app.get("/watchlist").await.assert_redirect_to("/login");
    app.post("/watchlist")
        .form([("coingecko_id", "bitcoin")])
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/watchlist/{}", coin.id))
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("watched_coins", 1).await;
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_watchlist_loads_coins_with_the_last_day_of_prices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let coin = create!(WatchedCoin::factory() { name: "Bitcoin", last_price: "875445225".parse::<Decimal>()? }).await?;
    for (hours_ago, price) in [(1, "3"), (25, "1"), (2, "2")] {
        create!(PriceSnapshot::factory() {
            watched_coin_id: coin.id,
            price: price.parse::<Decimal>()?,
            captured_at: laravel::now().minus(hours_ago.hours()),
        })
        .await?;
    }

    let page = app.get("/watchlist").acting_as(&user).await.assert_inertia();

    page.component("Watchlist/Index")
        .missing("coins")
        .deferred("default", &["coins"]);
    page.load_deferred_props()
        .await
        .has_count("coins", 1)
        .equals("coins.0.name", "Bitcoin")
        .equals("coins.0.last_price", "875445225")
        .equals("coins.0.sparkline", json!(["2", "3"]));

    Ok(())
}

#[laravel::test]
async fn a_price_keeps_every_digit(_app: Application) -> laravel::Result<()> {
    let price: Decimal = "1987654321.123456789012".parse()?;

    let coin = create!(WatchedCoin::factory() { last_price: price.clone() }).await?;

    assert_eq!(WatchedCoin::find_or_fail(coin.id).await?.last_price, price);

    Ok(())
}
