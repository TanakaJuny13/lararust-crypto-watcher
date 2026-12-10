<script lang="ts">
    import type { HTMLInputAttributes } from 'svelte/elements';

    interface Props extends HTMLInputAttributes {
        label?: string;
        hint?: string;
        error?: string;
        value?: string;
    }

    let { label, hint, error, value = $bindable(), class: className, ...rest }: Props = $props();

    const id = $props.id();
</script>

<div class="flex flex-col gap-1.5">
    {#if label}
        <label for={id} class="font-medium">{label}</label>
    {/if}

    <input
        {...rest}
        {id}
        bind:value
        aria-invalid={error ? true : undefined}
        aria-describedby={error || hint ? `${id}-help` : undefined}
        class={[
            'bg-panel placeholder:text-fg-muted/60 h-8 w-full rounded-md border px-2.5 disabled:opacity-50',
            error ? 'border-danger' : 'border-line',
            className,
        ]}
    />

    {#if error || hint}
        <div id="{id}-help" class="flex flex-col gap-1">
            {#if error}
                <p role="alert" class="text-danger">{error}</p>
            {/if}
            {#if hint}
                <p class="text-fg-muted">{hint}</p>
            {/if}
        </div>
    {/if}
</div>
