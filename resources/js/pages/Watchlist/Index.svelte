<script module lang="ts">
    export const layout = { title: 'Watchlist' };
</script>

<script lang="ts">
    import { router, usePoll } from '@inertiajs/svelte';
    import ArrowDown from '@lucide/svelte/icons/arrow-down';
    import ArrowUp from '@lucide/svelte/icons/arrow-up';
    import Coins from '@lucide/svelte/icons/coins';
    import Plus from '@lucide/svelte/icons/plus';
    import Search from '@lucide/svelte/icons/search';

    import Badge from '@/components/Badge.svelte';
    import Button from '@/components/Button.svelte';
    import DataTable from '@/components/DataTable.svelte';
    import Dialog from '@/components/Dialog.svelte';
    import PriceCell from '@/components/PriceCell.svelte';
    import RowMenu from '@/components/RowMenu.svelte';
    import Sparkline from '@/components/Sparkline.svelte';
    import { addCoinPanel } from '@/lib/add-coin.svelte';
    import { useClock } from '@/lib/clock.svelte';
    import { timeAgo } from '@/lib/format';
    import type { Coin } from '@/types';

    interface Props {
        coins?: Coin[];
    }

    let { coins }: Props = $props();

    usePoll(30_000, { only: ['coins'] });

    const clock = useClock();

    // Keeps the last list on screen while a reload is still fetching the deferred prop...
    let latest = $state.raw<Coin[]>();

    $effect.pre(() => {
        if (coins) latest = coins;
    });

    const sorts = {
        name: { label: 'Name', compare: (a: Coin, b: Coin) => a.name.localeCompare(b.name) },
        price: { label: 'Price', compare: (a: Coin, b: Coin) => Number(b.last_price) - Number(a.last_price) },
        change: {
            label: '24h change',
            compare: (a: Coin, b: Coin) => Number(b.price_change_24h ?? -Infinity) - Number(a.price_change_24h ?? -Infinity),
        },
    };

    let query = $state('');
    let sort = $state<keyof typeof sorts>('name');

    const visible = $derived.by(() => {
        const term = query.trim().toLowerCase();

        return latest
            ?.filter((coin) => coin.name.toLowerCase().includes(term) || coin.symbol.toLowerCase().includes(term))
            .toSorted(sorts[sort].compare);
    });

    const count = $derived.by(() => {
        if (!latest || !visible) return 'Loading…';

        const total = `${latest.length} ${latest.length === 1 ? 'coin' : 'coins'}`;

        return visible.length === latest.length ? total : `${visible.length} of ${total}`;
    });

    const columns = [
        { label: 'Coin' },
        { label: 'Last price', class: 'text-right' },
        { label: '24h change', class: 'text-right' },
        { label: 'Last 24 hours', class: 'hidden lg:table-cell' },
        { label: 'Updated', class: 'hidden sm:table-cell' },
        { label: 'Actions', class: 'w-10 text-right', hideLabel: true },
    ];

    let doomed = $state<Coin>();
    let removing = $state(false);

    function remove() {
        if (!doomed) return;

        router.delete(`/watchlist/${doomed.id}`, {
            preserveScroll: true,
            onStart: () => (removing = true),
            onFinish: () => {
                removing = false;
                doomed = undefined;
            },
        });
    }
</script>

{#if latest?.length === 0}
    <div class="border-line bg-panel m-auto flex w-full max-w-sm flex-col items-center gap-3 rounded-md border p-8 text-center">
        <Coins class="text-fg-muted size-6" aria-hidden="true" />
        <div class="flex flex-col gap-1">
            <h2 class="text-sm font-semibold">No coins yet</h2>
            <p class="text-fg-muted">Add a coin to start tracking its price in rupiah.</p>
        </div>
        <Button variant="primary" onclick={() => (addCoinPanel.open = true)}>
            <Plus class="size-3.5" aria-hidden="true" />
            Add coin
        </Button>
    </div>
{:else}
    <div class="flex flex-wrap items-center gap-2 pb-3">
        <div class="relative w-full sm:w-64">
            <Search class="text-fg-muted pointer-events-none absolute top-2 left-2.5 size-4" aria-hidden="true" />
            <input
                type="search"
                bind:value={query}
                aria-label="Filter by name or symbol"
                placeholder="Filter by name or symbol"
                class="bg-panel border-line placeholder:text-fg-muted/60 h-8 w-full rounded-md border pr-2.5 pl-8"
            />
        </div>

        <label class="text-fg-muted flex items-center gap-2">
            Sort by
            <select bind:value={sort} class="bg-panel border-line text-fg h-8 rounded-md border px-2">
                {#each Object.entries(sorts) as [value, option] (value)}
                    <option {value}>{option.label}</option>
                {/each}
            </select>
        </label>

        <p class="text-fg-muted ml-auto font-mono tabular-nums" aria-live="polite">{count}</p>
    </div>

    <DataTable label="Watched coins" {columns} rows={visible}>
        {#snippet cells(coin)}
            <td>
                <div class="flex flex-col items-start py-1 sm:flex-row sm:items-center sm:gap-2">
                    <span class="font-medium">{coin.name}</span>
                    <Badge class="uppercase">{coin.symbol}</Badge>
                </div>
            </td>
            <td class="text-right whitespace-nowrap">
                <PriceCell price={coin.last_price} />
            </td>
            <td class="text-right">
                {#if coin.price_change_24h === null}
                    <span class="text-fg-muted">–</span>
                {:else}
                    {@const change = Number(coin.price_change_24h)}
                    <Badge tone={change < 0 ? 'negative' : 'positive'}>
                        {#if change < 0}
                            <ArrowDown class="size-3" aria-hidden="true" />
                        {:else}
                            <ArrowUp class="size-3" aria-hidden="true" />
                        {/if}
                        {change > 0 ? '+' : ''}{change.toFixed(2)}%
                    </Badge>
                {/if}
            </td>
            <td class="hidden lg:table-cell">
                <Sparkline points={coin.sparkline} />
            </td>
            <td class="text-fg-muted hidden whitespace-nowrap sm:table-cell">
                {coin.last_price_at ? timeAgo(coin.last_price_at, clock.now) : '–'}
            </td>
            <td class="text-right">
                <RowMenu label="Actions for {coin.name}" onremove={() => (doomed = coin)} />
            </td>
        {/snippet}
    </DataTable>

    {#if visible?.length === 0}
        <p class="text-fg-muted py-6 text-center">No coins match “{query.trim()}”.</p>
    {/if}
{/if}

<Dialog open={doomed !== undefined} onclose={() => (doomed = undefined)} title="Remove {doomed?.name ?? 'coin'}?">
    <p class="text-fg-muted">It leaves your watchlist and its price history is deleted.</p>

    {#snippet footer()}
        <Button onclick={() => (doomed = undefined)}>Cancel</Button>
        <Button variant="danger" loading={removing} onclick={remove}>Remove</Button>
    {/snippet}
</Dialog>
