<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';
    import ChartLine from '@lucide/svelte/icons/chart-line';
    import Coins from '@lucide/svelte/icons/coins';
    import LogOut from '@lucide/svelte/icons/log-out';
    import Menu from '@lucide/svelte/icons/menu';
    import Plus from '@lucide/svelte/icons/plus';
    import { onMount, type Snippet } from 'svelte';

    import AddCoinPanel from '@/components/AddCoinPanel.svelte';
    import Button from '@/components/Button.svelte';
    import SidePanel from '@/components/SidePanel.svelte';
    import Toast from '@/components/Toast.svelte';
    import { addCoinPanel } from '@/lib/add-coin.svelte';
    import { useClock } from '@/lib/clock.svelte';
    import { timeAgo } from '@/lib/format';
    import { appName, currentUser } from '@/lib/shared';
    import { dismiss, notify, toasts } from '@/lib/toasts.svelte';
    import type { Coin } from '@/types';

    interface Props {
        title?: string;
        children: Snippet;
    }

    let { title = '', children }: Props = $props();

    const clock = useClock();
    const user = $derived(currentUser());
    const onWatchlist = $derived(page.url.startsWith('/watchlist'));

    let menuOpen = $state(false);
    let updatedAt = $state<string>();

    // `coins` is missing while a reload fetches it, so the last known time stays up...
    $effect(() => {
        const coins = page.props.coins as Coin[] | undefined;

        if (!coins) return;

        updatedAt = coins
            .map((coin) => coin.last_price_at)
            .filter((time) => time !== null)
            .sort()
            .at(-1);
    });

    onMount(() => {
        const listeners = [
            router.on('flash', (event) => {
                const { toast, error } = event.detail.flash;

                if (typeof toast === 'string') notify('success', toast);
                if (typeof error === 'string') notify('error', error);
            }),
            router.on('httpException', (event) => {
                event.preventDefault();
                notify('error', `Something went wrong (error ${event.detail.response.status}).`);
            }),
            router.on('networkError', () => notify('error', "Couldn't reach the server.")),
            router.on('navigate', () => (menuOpen = false)),
        ];

        return () => listeners.forEach((stop) => stop());
    });
</script>

{#snippet navigation()}
    <div class="flex h-full flex-col">
        <nav aria-label="Main" class="grow p-2">
            <Link
                href="/watchlist"
                aria-current={onWatchlist ? 'page' : undefined}
                class={[
                    'flex items-center gap-2 rounded-md px-2 py-1.5 font-medium',
                    onWatchlist ? 'bg-raised text-accent' : 'text-fg-muted hover:bg-raised hover:text-fg',
                ]}
            >
                <Coins class="size-4" aria-hidden="true" />
                Watchlist
            </Link>
        </nav>

        {#if user}
            <div class="border-line flex flex-col gap-1 border-t p-2">
                <div class="px-2 py-1">
                    <p class="truncate font-medium">{user.name}</p>
                    <p class="text-fg-muted truncate">{user.email}</p>
                </div>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    class="text-fg-muted hover:bg-raised hover:text-fg flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5"
                >
                    <LogOut class="size-4" aria-hidden="true" />
                    Log out
                </Link>
            </div>
        {/if}
    </div>
{/snippet}

<div class="flex h-dvh">
    <aside class="bg-panel border-line hidden w-52 shrink-0 flex-col border-r md:flex">
        <div class="border-line flex h-12 shrink-0 items-center gap-2 border-b px-4 font-semibold">
            <ChartLine class="text-accent size-4" aria-hidden="true" />
            <span class="truncate">{appName()}</span>
        </div>
        <div class="min-h-0 grow">
            {@render navigation()}
        </div>
    </aside>

    <div class="flex min-w-0 grow flex-col">
        <header class="bg-panel border-line flex h-12 shrink-0 items-center gap-3 border-b px-3 md:px-4">
            <button
                type="button"
                onclick={() => (menuOpen = true)}
                aria-label="Open menu"
                class="text-fg-muted hover:bg-raised hover:text-fg rounded-sm p-1 md:hidden"
            >
                <Menu class="size-4" aria-hidden="true" />
            </button>

            <div class="flex min-w-0 items-center gap-2">
                <span class="text-fg-muted hidden truncate sm:inline">{appName()}</span>
                <span class="text-line hidden sm:inline" aria-hidden="true">/</span>
                <h1 class="truncate font-medium">{title}</h1>
            </div>

            <div class="ml-auto flex items-center gap-3">
                {#if updatedAt}
                    <span class="text-fg-muted flex items-center gap-1.5 whitespace-nowrap">
                        <span class="bg-accent size-1.5 rounded-full" aria-hidden="true"></span>
                        <span class="hidden sm:inline">Updated</span>
                        {timeAgo(updatedAt, clock.now)}
                    </span>
                {/if}
                <Button variant="primary" onclick={() => (addCoinPanel.open = true)}>
                    <Plus class="size-3.5" aria-hidden="true" />
                    Add coin
                </Button>
            </div>
        </header>

        <main class="flex min-h-0 grow flex-col p-3 md:p-4">
            {@render children()}
        </main>
    </div>
</div>

<SidePanel side="left" open={menuOpen} onclose={() => (menuOpen = false)} title={appName()}>
    {@render navigation()}
</SidePanel>

<AddCoinPanel />

<div class="pointer-events-none fixed right-3 bottom-3 z-50 flex flex-col items-end gap-2">
    {#each toasts as toast (toast.id)}
        <Toast {toast} ondismiss={() => dismiss(toast.id)} />
    {/each}
</div>
