# Plan: Crypto Price Watchlist

Implementation plan for [TASK.md](TASK.md). Framework docs are those bundled with `laravel-rust` 0.2.0 (`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`); each step names the guide it relies on.

## Findings that change the task as written

1. **There is no starter login to keep.** The app has a `User` model, a `users` table and the session guard, but no login, logout or registration routes or pages (`authentication.md`: "leaving login, registration, and logout routes up to your application"). So "disable registration" needs no work, and this plan **adds** a minimal login page and logout. The single user comes from the existing seeder (`test@example.com` / `password`).
2. **`cargo test` failed on Windows before any changes** (`BUG: generated un-parseable URL: InvalidPort`). Fixed in Phase 0.

## Decisions this plan makes (change them before starting if you disagree)

| Topic | Decision | Why |
| --- | --- | --- |
| Home route | `/` redirects to `/watchlist`; delete `Welcome.svelte`, its handler and `tests/welcome.rs` | Single-purpose app; the watchlist is the home page (`#[laravel::auth::page(home)]`) |
| Adding a coin (validate + metadata + first price) | One call: `GET /coins/markets?vs_currency=idr&ids=<id>`. An empty array means an unknown id | Returns `id`, `symbol`, `name`, `current_price` and `price_change_percentage_24h` together |
| Batched price fetch | `GET /simple/price?ids=a,b,c&vs_currencies=idr&include_24hr_change=true` | Matches TASK's `vs_currencies=idr`; one request for all coins |
| `price_change_24h` | Stores the **24h percentage change** (e.g. `-2.31`) | That's what the change pill shows; the absolute IDR change isn't needed |
| Price columns | **Text** columns, read as `Decimal` | SQLite stores a `decimal` column as a float (about 15 digits). Don't sort or compare prices in SQL |
| API key header | `x-cg-demo-api-key`, sent only when `COINGECKO_API_KEY` is set | CoinGecko's free "Demo" key. A Pro key needs `x-cg-pro-api-key` and the pro base URL; out of scope |
| Sparkline data | Snapshots from the last 24h, fetched in **one** query for all coins and grouped in Rust | Eager-loading `has_many` would pull up to 30 days × 288 rows per coin |
| Icon set | `@lucide/svelte` | The Svelte 5 build of Lucide; `lucide-svelte` is the legacy Svelte 4 package |
| Light theme | Skipped | TASK says only if cheap; dark is the priority |

## Phase 0 — Fix the test database ✅ Done

- **Cause:** `refresh_database()` converts the SQLite path to a URL to check for an in-memory database. A Windows path with backslashes (`sqlite://d:\...`) has no `/`, so all of it is parsed as host and port, and `sqlx-sqlite` panics.
- **Fix:** `src/testing.rs` passes `CARGO_MANIFEST_DIR` to `for_testing` with forward slashes. No effect on Linux.
- **Checkpoint met:** `tests/api.rs` and `tests/welcome.rs` pass.

## Phase 1 — Config, data model, auth ✅ Done

Skills: `database-and-models`, `auth-and-authorization`.

1. **Config** — `src/config/services.rs`, next to `Sentry` (`configuration.md#your-own-configuration-sections`):
   ```rust
   #[derive(Clone, Section)]
   pub struct CoinGecko {
       #[env("COINGECKO_BASE_URL", default = "https://api.coingecko.com/api/v3")]
       pub base_url: String,
       #[env("COINGECKO_API_KEY")]
       pub api_key: Option<String>,
       #[env("PRICE_REFRESH_MINUTES", default = 5)]
       pub refresh_minutes: u32,
   }
   ```
   Add the three variables to `.env.example`. Never `Debug`-print or log this section, and never put it in props.
2. **Migrations** (`migrations.md`, `schema.md`): `create_watched_coins_table` and `create_price_snapshots_table` with the columns in TASK.md. Snapshots use `foreign_id("watched_coin_id").constrained().cascade_on_delete()` and `index(["watched_coin_id", "captured_at"])`.
3. **Models** (`models.md`, `model-relationships.md`, `factories.md`):
   - `src/models/watched_coin.rs`: `WatchedCoin` with `Decimal` prices, `#[has_many] snapshots`, and `WatchedCoinFactory`. No policy: there is a single user and the auth middleware already guards every route.
   - `src/models/price_snapshot.rs`: `PriceSnapshot` with `#[belongs_to] coin`, and `PriceSnapshotFactory`.
   - Re-export both from `src/models/mod.rs`.
4. **Auth** (`authentication.md`):
   - `src/http/handlers/sessions.rs`: `create` (login page, `#[laravel::auth::page(login)]`), `store` (`Valid<Login>` + `auth.attempt`, throttled with `rate_limit::check`/`hit` as in "Throttling login attempts"), and `destroy` (logout + `inertia.clear_history()`).
   - Routes: `/login` behind `RedirectIfAuthenticated`, `POST /logout` and every watchlist route behind `Authenticate`.
   - Turn on `encrypt_history(true)` in `HandleInertiaRequests::configure`.
   - Share `auth.user` (`id`, `name`, `email` only) from `HandleInertiaRequests::share`.
- **Checkpoint met:** `migrate:fresh --seed` runs cleanly on a fresh database, clippy is clean, and `tests/sessions.rs` and `tests/watched_coins.rs` pass. Login currently redirects to `/`; Phase 3 points it at the watchlist.

## Phase 2 — CoinGecko client, job, schedule ✅ Done

- `src/services/coingecko.rs`: `market(id)` (for adding a coin) and `prices(ids)` (batched). Retries connection errors, 429 and 5xx up to 3 times.
- `Decimal` would deserialize JSON numbers through `f64`, so prices are read from the number's raw text.
- `src/actions/watchlist.rs`: `record_prices` updates coins and inserts snapshots in one transaction.
- `src/jobs/fetch_prices.rs`: skips an empty watchlist, and releases itself for `Retry-After` on a 429. No `failed` hook, since the framework already logs and stores failed jobs.
- `src/console/mod.rs`: fetch every `PRICE_REFRESH_MINUTES`, prune daily. No `without_overlapping`, since the scheduled task only dispatches the job.
- `bun run dev` and `compose.yaml` now run the scheduler (`schedule:work`) next to the queue worker.
- **Checkpoint met:** `tests/fetch_prices_job.rs` and `tests/prune_snapshots.rs` pass, and a live CoinGecko fetch works locally and in Docker.

## Phase 3 — Watchlist handlers and routes ✅ Done

- `src/http/handlers/watched_coins.rs`: `index`, `store`, `destroy`. Routes: `GET /watchlist`, `POST /watchlist` (10 per minute), `DELETE /watchlist/{watched_coin}`. `/` redirects to `/watchlist`.
- The only page prop is the deferred `coins`. "Last updated" is derived from it in the browser, and the page polls it every 30 seconds, so `refresh_seconds` and `last_updated_at` aren't needed.
- `resources/js/pages/Watchlist/Index.svelte` is a plain working version for Phase 5 to restyle. The Welcome page is gone.
- **Checkpoint met:** feature tests pass, and add, duplicate, unknown id, remove and logout work in a real browser with live prices.

## Phase 4 — Tests ✅ Done (written alongside Phases 1–3)

Skill: `testing-laravel-rust-apps`. Every test that touches CoinGecko uses `client::fake().with(...).prevent_stray_requests()`.

| File | Tests |
| --- | --- |
| `tests/watched_coins.rs` | Adding `bitcoin` succeeds: redirect, row with a price, one snapshot, `toast` flash. An unknown id gives a `coingecko_id` error and no row. A duplicate id gives a `coingecko_id` error. A guest posting is redirected to `/login` and nothing is stored. A guest visiting `/watchlist` is redirected. Removing a coin deletes its snapshots. The index renders `Watchlist/Index` with `coins` deferred; `load_deferred_props()` shows coin fields and `sparkline`, with no secrets |
| `tests/fetch_prices_job.rs` | Updates `last_price`, `price_change_24h` and `last_price_at`, and stores one snapshot per coin. Makes no HTTP call with an empty watchlist (`http.assert_sent_count(0)`). A 429 releases rather than fails. A connection failure fails the attempt without panicking |
| `tests/prune_snapshots.rs` | With `app.travel(..)`, snapshots older than 30 days are deleted and newer ones kept |
| `tests/sessions.rs` | Login with valid credentials; wrong password gives an `email` error; logout |

**Checkpoint:** `cargo test` and `cargo clippy --all-targets -- -D warnings` pass.

## Phase 5 — Frontend (Svelte 5) ✅ Done

- Theme tokens in `resources/css/app.css`; components in `resources/js/components/`; persistent `layouts/AppLayout.svelte`; restyled Watchlist, Login and Error pages.
- `Dialog` and `SidePanel` share `Modal.svelte`, built on the native `<dialog>` for Escape, focus trapping and focus return.
- The watchlist guards on `coins === undefined` instead of `<Deferred>`, so the last list stays on screen while a reload fetches it.
- Toasts: success and error flash data, plus network and unexpected-response errors.
- `APP_NAME` is now "Price Watch".
- Also fixed: `bun run dev` didn't restart on code changes on Windows (removed `--signal SIGTERM` from the nodemon scripts).
- **Checkpoint met:** `types:check`, `check` and `build` pass, and the whole flow works in a real browser at desktop and phone widths.

## Phase 6 — Final verification ✅ Done

- `migrate:fresh --seed` runs cleanly on a fresh database.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (25 tests) pass.
- `bun run types:check`, `bun run check` and `bun run build` pass.
- With live CoinGecko and a 1-minute interval: added `bitcoin`, then two scheduled fetches updated the price and sparkline on the open page without a reload.

## Risks

- **CoinGecko's free tier** allows about 30 calls a minute and sometimes returns 429. The add-coin throttle and the job's single batched call keep usage low.
- **Cron with `*/N`** fires at minutes divisible by N, not N minutes after start. Values that don't divide 60 (e.g. 7) give an uneven gap at the top of the hour.
