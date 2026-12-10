---
name: inertia-frontend
description: Builds Inertia v3, Svelte 5, TypeScript, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Svelte 5 + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) for Laravel for Rust's server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and testing). For client-side Inertia v3 APIs (`@inertiajs/svelte`, `<Form>`, `useForm`, persistent layouts, manual visits, scroll management), you can also consult the official Inertia docs at https://inertiajs.com/docs/v3 (pick the Svelte tab in the code samples)—just note that server-side examples there are written in Laravel PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia client entry point (`createInertiaApp` from `@inertiajs/svelte`).
- `resources/js/pages/` — Page components matching `inertia::render("Posts/Index", ...)` → `resources/js/pages/Posts/Index.svelte`.
- `resources/js/pages/Error.svelte` — Custom Inertia error page.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, root view, error page, and asset versioning.

Put reusable components in `resources/js/components/`, layouts in `resources/js/layouts/`, and shared types in `resources/js/types/`. Keep types used by only one page in the page file (inside `<script lang="ts">`, or `<script module lang="ts">` if they must be exported).

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("Resource/Page", props! { ... })`. Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or tokens) into serialized props.
- Use `HandleInertiaRequests::share` for shared props, such as an authenticated user summary or the app name.
- For a one-time message after a form submission, call `inertia::flash` before returning the redirect. Read the message from the page's `flash` data and check its type before rendering it, for example with `typeof toast === 'string'`.
- The starter's `props.status` comes from session flash, such as a notice set with `Redirect::with` before Inertia middleware runs. See `inertia.md#expired-pages` in the installed docs for that pattern.
- Return `redirect!(...)` or `Redirect::to(...)` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors attached to the form.

## Svelte 5, Inertia v3 & Tailwind v4 Conventions

### Svelte 5 (runes only)

- Always write Svelte 5 syntax. Never use Svelte 4 patterns in new code:
  - Props: `let { posts, filters }: Props = $props();` — not `export let`.
  - State: `$state(...)`; derived values: `$derived(...)` / `$derived.by(...)` — not `$:` reactive statements.
  - Side effects: `$effect(...)` (only for real side effects; prefer `$derived` for computed values).
  - Events: `onclick={...}`, `oninput={...}` — not `on:click`.
  - Children and slots: `{@render children?.()}` and `{#snippet name()}...{/snippet}` — not `<slot />`.
  - Inertia state: `useForm` returns a reactive object and `page` is reactive state, so use `form.processing` and `page.props` directly — no `$form` or `$page` store syntax.
- Always use `<script lang="ts">`.
- Type every page component's props explicitly with a `Props` interface that matches the Rust `props! { ... }` payload:

  ```svelte
  <script lang="ts">
    import { Link } from '@inertiajs/svelte';

    interface Props {
      posts: { id: number; title: string }[];
    }

    let { posts }: Props = $props();
  </script>
  ```

- Props are reactive: do not copy them into `$state` unless you intend to diverge from the server value (and then reset it explicitly when the prop changes).

### Inertia

- Always use Inertia's `<Link>` component (not `<a>` tags) for internal links so navigation stays client-side.
- Prefer Inertia's `<Form>` component from `@inertiajs/svelte` for form submissions (it handles CSRF, validation errors, `processing`, and resets cleanly). Use `useForm` only when you need programmatic control, and never submit raw `<form>` elements without Inertia.
- Always handle the initial `undefined` state with a loading or skeleton state when rendering deferred props (use Inertia's `<Deferred>` component with a `{#snippet fallback()}` block, or guard with `{#if prop === undefined}`).
- Use persistent layouts by exporting a `layout` from the page's `<script module>` block, or by setting a default with the `layout: (name, page) => ...` option of `createInertiaApp` in `app.ts`. Do not wrap every page in the layout manually, because that remounts the layout on each visit.
- Shared props from `HandleInertiaRequests::share` (such as the authenticated user) are read through Inertia's page object. Wrap that access in a small typed helper in `resources/js/` rather than repeating casts in every component.
- Set page titles and meta tags in Rust with `head::merge` (see `<docs>/head.md#in-inertia-pages`). The app enables `serverHead`, so a `<title>` in `<svelte:head>` would duplicate the server's.

### Tailwind v4

- Configure Tailwind CSS v4 theme tokens in `resources/css/app.css` with `@import "tailwindcss";` and `@theme` (do not create a `tailwind.config.js`).
- Avoid deprecated v3 utilities (`bg-opacity-*` → `bg-blue-500/50`, `flex-shrink-*` → `shrink-*`, `flex-grow-*` → `grow-*`), prefer `gap-*` over margins for spacing between siblings, and match existing `dark:` variants if the app supports dark mode.
- Prefer Tailwind utilities in markup over `<style>` blocks. Use scoped `<style>` only for things utilities cannot express.

### SSR and build

- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or random values from Rust props, and keep browser-only code (`window`, `document`, `localStorage`) inside `onMount` or `$effect`, which do not run on the server.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `bun run build` (or ensure `bun run dev` is running).

## Verification Commands

```sh
bun run types:check   # svelte-check typecheck (svelte-check --tsconfig ./tsconfig.json)
bun run check         # Vite Plus lint/format check
bun run build         # Production frontend build
bun run build:ssr     # Production client + SSR build
```

This project uses Bun as its JavaScript runtime and package manager. Use `bun install` and `bun add <pkg>` (`bun add -d` for dev dependencies) instead of `npm`, and `bunx` instead of `npx`. Run installed binaries in `package.json` scripts with `bun run --bun <bin>`, because `bunx --bun vp` fails on Windows. Commit `bun.lock` and never create `package-lock.json`, `yarn.lock` or `pnpm-lock.yaml`.