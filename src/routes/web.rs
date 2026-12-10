use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{sessions, watched_coins};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/watchlist");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/watchlist", watched_coins::index);
        // Each add calls CoinGecko, which has a rate limit of its own...
        route
            .post("/watchlist", watched_coins::store)
            .middleware(Throttle::per_minute(10).bucket("watchlist-store"));
        route.delete("/watchlist/{watched_coin}", watched_coins::destroy);

        route.post("/logout", sessions::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
