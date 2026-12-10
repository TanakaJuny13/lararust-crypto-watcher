<script lang="ts">
    import LoaderCircle from '@lucide/svelte/icons/loader-circle';
    import type { Snippet } from 'svelte';
    import type { HTMLButtonAttributes } from 'svelte/elements';

    interface Props extends HTMLButtonAttributes {
        variant?: 'primary' | 'secondary' | 'danger';
        loading?: boolean;
        children: Snippet;
    }

    let {
        variant = 'secondary',
        loading = false,
        disabled = false,
        type = 'button',
        class: className,
        children,
        ...rest
    }: Props = $props();

    const variants = {
        primary: 'border-accent bg-accent text-accent-fg hover:bg-accent/85',
        secondary: 'border-line bg-raised text-fg hover:border-fg-muted/60',
        danger: 'border-danger/60 bg-danger/15 text-danger hover:bg-danger/25',
    };
</script>

<button
    {...rest}
    {type}
    disabled={disabled || loading}
    class={[
        'inline-flex h-8 shrink-0 items-center justify-center gap-1.5 rounded-md border px-3 font-medium whitespace-nowrap transition-colors disabled:cursor-not-allowed disabled:opacity-50',
        variants[variant],
        className,
    ]}
>
    {#if loading}
        <LoaderCircle class="size-3.5 animate-spin" aria-hidden="true" />
    {/if}
    {@render children()}
</button>
