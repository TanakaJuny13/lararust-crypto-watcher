<script lang="ts">
    import { formatRupiah } from '@/lib/format';

    interface Props {
        price: `${number}`;
    }

    let { price }: Props = $props();

    // Derived, so a reload that returns the same price doesn't count as a change...
    const value = $derived(Number(price));

    let previous: number | undefined;
    let direction = $state<'up' | 'down'>();

    $effect(() => {
        const before = previous;
        previous = value;

        if (before === undefined || before === value) return;

        direction = value > before ? 'up' : 'down';
        const timer = setTimeout(() => (direction = undefined), 1200);

        return () => clearTimeout(timer);
    });
</script>

<span
    data-direction={direction}
    class={[
        'rounded-sm px-1 py-0.5 font-mono tabular-nums',
        direction === 'up' && 'animate-flash-up',
        direction === 'down' && 'animate-flash-down',
    ]}
>
    {formatRupiah(price)}
</span>
