<script lang="ts">
    import X from '@lucide/svelte/icons/x';
    import type { Snippet } from 'svelte';

    import Modal from './Modal.svelte';

    interface Props {
        open: boolean;
        onclose: () => void;
        title: string;
        side?: 'left' | 'right';
        children: Snippet;
    }

    let { open, onclose, title, side = 'right', children }: Props = $props();

    const id = $props.id();
</script>

<Modal
    {open}
    {onclose}
    labelledby={id}
    class={[
        'my-0 h-dvh max-h-dvh',
        side === 'right'
            ? 'motion-safe:open:animate-slide-in-right mr-0 ml-auto w-[min(26rem,100%)] border-l'
            : 'motion-safe:open:animate-slide-in-left mr-auto ml-0 w-60 border-r',
    ].join(' ')}
>
    <div class="flex h-full flex-col">
        <header class="border-line flex h-12 shrink-0 items-center justify-between border-b px-4">
            <h2 {id} class="text-sm font-semibold">{title}</h2>
            <button
                type="button"
                onclick={onclose}
                aria-label="Close"
                class="text-fg-muted hover:bg-raised hover:text-fg rounded-sm p-1"
            >
                <X class="size-4" aria-hidden="true" />
            </button>
        </header>
        <div class="min-h-0 grow overflow-y-auto">
            {@render children()}
        </div>
    </div>
</Modal>
