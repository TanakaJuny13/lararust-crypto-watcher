# Task: Crypto Price Watchlist

Build a single-user crypto watchlist in this Laravel for Rust application. It only watches prices: the user picks coins, the app fetches their prices from CoinGecko on a schedule, and shows them with recent history. No alerts, notifications, trading or portfolio tracking.

## Before you start

1. Read `.agents/skills/writing-laravel-rust-apps/SKILL.md` and follow it. Locate the bundled framework docs with `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`, and check the relevant guide in `<docs>` before using any framework API. Never guess from Laravel PHP.
2. Load the matching skill before each kind of work: `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `inertia-frontend`, `testing-laravel-rust-apps`.
3. Look at the existing handlers, models, routes and tests, and follow the patterns already in the app.
4. Frontend stack: Inertia v3, Svelte 5 (runes only), TypeScript, Tailwind v4. The runtime and package manager is Bun (`bun install`, `bun add`, `bun run`, `bunx`). Do not use npm.

## Decisions already made

- Price source: CoinGecko public API, using the framework's HTTP client (`http-client.md`).
- Users: single user. Keep the starter's login, disable or remove public registration, and put every watchlist route behind auth.
- Display currency: IDR (`vs_currencies=idr`). Store prices as a decimal-safe type, not a float. Check `models.md` for the supported types.

## Configuration

Read these through the framework's config system (`configuration.md`) and add them to `.env.example`:

- `COINGECKO_BASE_URL` (default `https://api.coingecko.com/api/v3`)
- `COINGECKO_API_KEY` (optional; send it as a header only when set)
- `PRICE_REFRESH_MINUTES` (default 5)

Never log secrets or pass them to Inertia props.

## Data model

Create migrations and models (keep each model's factory, enums and policy in its own model file):

- `watched_coins`: id, `coingecko_id` (unique, e.g. `bitcoin`), `symbol`, `name`, `last_price`, `price_change_24h` (nullable), `last_price_at` (nullable), timestamps.
- `price_snapshots`: id, `watched_coin_id` (foreign key, cascade delete), `price`, `captured_at`. Index on (`watched_coin_id`, `captured_at`).

A coin has many snapshots (`model-relationships.md`).

## Backend work

1. **Watchlist handlers** (`src/http/handlers/`): index, store and destroy for coins.
   - On store, validate the CoinGecko id by calling the API. Reject unknown ids with a validation error on the form, and reject duplicates.
   - On store, fetch the first price right away so the new row isn't empty.
2. **Price fetch job** (`src/jobs/`): one batched request for all watched coins, then update `last_price`, `price_change_24h` and `last_price_at`, and insert one `price_snapshots` row per coin. On HTTP 429 or network failure, retry with backoff and never crash the worker. Skip the run quietly if no coins are watched.
3. **Scheduler**: register the price fetch to run every `PRICE_REFRESH_MINUTES` (`scheduling.md`).
4. **Pruning**: add a scheduled task that deletes snapshots older than 30 days.
5. **Rate limiting**: limit the add-coin endpoint (`rate-limiting.md`), since it calls CoinGecko.

Handlers redirect after every mutating request and pass only the props the page needs.

## Frontend work (Svelte 5)

Follow `.agents/skills/inertia-frontend/SKILL.md`.

### Design direction: Supabase-dashboard style

Match the look and feel of the Supabase dashboard: a dark, dense, developer-tool UI. Recreate the style only. Do not use Supabase's logo, name, icons or other brand assets; use a neutral app name and a generic icon set such as `lucide-svelte`.

- **Theme tokens:** define them in `resources/css/app.css` under `@theme`, and use them everywhere instead of raw hex values.
  - Dark by default with near-black surfaces: app background about `#1c1c1c`, panels and sidebar about `#171717`, raised surfaces about `#232323`, hairline borders about `#2e2e2e`.
  - Text in two tones: primary near-white, secondary and muted grey.
  - A single green accent (about `#3ecf8e`) for the primary button, active nav item, focus ring and positive price change. Negative change uses a muted red. Use no other accent colors.
  - Support a light theme with the same tokens and a `dark:` variant only if it is cheap. Dark is the priority.
- **Typography and spacing:** a clean sans-serif UI font at small sizes (13–14px body), `font-mono` with tabular numbers for prices, symbols and ids. Use tight, consistent spacing, small radii (4–6px) and 1px borders instead of shadows.
- **App shell** (`resources/js/layouts/AppLayout.svelte`, applied as a persistent layout):
  - A narrow left sidebar with the app name, a nav item for "Watchlist" (add placeholder-free items only; do not invent pages), and the user menu with logout at the bottom. The active item gets a subtle background and the green accent.
  - A top header bar with the page title, breadcrumb-style context, a "last updated" indicator, and the primary "Add coin" button on the right.
  - The sidebar collapses to a top bar or drawer on small screens.
- **Watchlist page** (`resources/js/pages/Watchlist/Index.svelte`): a table in the style of the Supabase Table Editor.
  - A toolbar above the table with a search/filter input (client-side filter by name or symbol), a sort control, and a row count.
  - Columns: coin (name with symbol in a muted mono badge), last price in IDR (right-aligned, mono), 24h change (a small coloured pill with an up or down arrow), a sparkline of recent snapshots, last updated (relative time), and a row actions menu.
  - Sticky header row, compact row height, hover highlight, and thin dividers. No zebra striping.
  - Row actions (a three-dot menu) include "Remove", which opens a confirmation dialog.
  - Empty state: a centred, bordered panel with a short message and the "Add coin" button.
  - Loading state: skeleton rows with a subtle pulse while data is pending.
- **Add coin:** a slide-over side panel from the right (the Supabase style), not a separate page. It holds an Inertia `<Form>` with the CoinGecko id input, helper text, inline validation errors, a loading state on submit, and Cancel and Add buttons. It closes on success.
- **Feedback:** small toast notifications in the bottom right for success and errors, driven by Inertia flash data (`inertia::flash` on the Rust side). Disabled and focus states must be visible, and all controls must be keyboard-accessible with a green focus ring.
- **Live refresh:** refresh the page data periodically (Inertia partial reload on an interval, cleaned up on destroy) so prices update without a manual reload. Briefly flash a price cell green or red when its value changes.
- Build small reusable components under `resources/js/components/`: `Button`, `Input`, `Badge`, `Dialog`, `SidePanel`, `Toast`, `Sparkline`, `DataTable` and `Skeleton`. Write them as Svelte 5 components with typed `$props()`, snippets for slots, and Tailwind utilities, with no UI library that conflicts with the Tailwind v4 setup.
- Use `<Link>` for navigation and a typed `Props` interface on every page.

## Tests

Follow `testing-laravel-rust-apps`. Mock CoinGecko and never call the real service in tests.

- Adding a coin: success, unknown id, duplicate, and unauthenticated access.
- Removing a coin deletes its snapshots.
- Price fetch job: updates the last price and stores a snapshot, and does nothing when the watchlist is empty.
- Inertia assertions for the index page component and its props.

## Done when

- Migrations run cleanly on a fresh database.
- `cargo clippy` has no warnings, and `cargo test` passes.
- `bun run types:check`, `bun run check` and `bun run build` pass.
- Manual check: add `bitcoin`, see its price appear, wait for a scheduled fetch, and see the price and sparkline update.

## Out of scope

Price alerts, Telegram or email notifications, multi-user support, portfolio or holdings tracking, trading, and any price source other than CoinGecko.