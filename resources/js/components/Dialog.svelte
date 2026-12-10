<script lang="ts">
    import type { Snippet } from 'svelte';

    import Modal from './Modal.svelte';

    interface Props {
        open: boolean;
        onclose: () => void;
        title: string;
        children: Snippet;
        footer: Snippet;
    }

    let { open, onclose, title, children, footer }: Props = $props();

    const id = $props.id();
</script>

<Modal {open} {onclose} labelledby={id} class="m-auto w-[min(24rem,calc(100%-2rem))] rounded-md border">
    <div class="flex flex-col gap-2 p-4">
        <h2 {id} class="text-sm font-semibold">{title}</h2>
        {@render children()}
    </div>
    <div class="border-line flex justify-end gap-2 border-t px-4 py-3">
        {@render footer()}
    </div>
</Modal>
