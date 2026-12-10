<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        tone?: 'neutral' | 'positive' | 'negative';
        class?: string;
        children: Snippet;
    }

    let { tone = 'neutral', class: className, children }: Props = $props();

    const tones = {
        neutral: 'border-line bg-raised text-fg-muted',
        positive: 'border-accent/30 bg-accent/10 text-accent',
        negative: 'border-danger/30 bg-danger/10 text-danger',
    };
</script>

<span
    class={[
        'inline-flex items-center gap-1 rounded-sm border px-1.5 py-0.5 font-mono text-[11px] leading-4 tabular-nums',
        tones[tone],
        className,
    ]}
>
    {@render children()}
</span>
