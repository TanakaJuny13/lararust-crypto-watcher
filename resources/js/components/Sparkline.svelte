<script lang="ts">
    interface Props {
        points: `${number}`[];
    }

    let { points }: Props = $props();

    const values = $derived(points.map(Number));
    const rising = $derived((values.at(-1) ?? 0) >= (values[0] ?? 0));
    const line = $derived.by(() => {
        const lowest = Math.min(...values);
        const range = Math.max(...values) - lowest;

        return values
            .map((value, index) => {
                const x = (index / (values.length - 1)) * 96 + 2;
                const y = range === 0 ? 12 : 22 - ((value - lowest) / range) * 20;

                return `${x},${y}`;
            })
            .join(' ');
    });
</script>

{#if values.length > 1}
    <svg
        viewBox="0 0 100 24"
        preserveAspectRatio="none"
        role="img"
        aria-label="Price over the last 24 hours: {rising ? 'up' : 'down'}"
        class={['h-6 w-24', rising ? 'text-accent' : 'text-danger']}
    >
        <polyline
            points={line}
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linejoin="round"
            vector-effect="non-scaling-stroke"
        />
    </svg>
{:else}
    <span class="text-fg-muted" title="The chart appears after the next price update">Collecting…</span>
{/if}
