<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        open: boolean;
        onclose: () => void;
        labelledby: string;
        class?: string;
        children: Snippet;
    }

    let { open, onclose, labelledby, class: className, children }: Props = $props();

    let dialog = $state<HTMLDialogElement>();

    // `showModal` gives Escape to close, a focus trap, and focus returning to the opener...
    $effect(() => {
        if (open && !dialog?.open) dialog?.showModal();
        if (!open && dialog?.open) dialog.close();
    });

    // Escape: update our state at once, because the dialog's `close` event arrives a frame late...
    function cancel(event: Event) {
        event.preventDefault();
        onclose();
    }

    // The browser can still close the dialog on its own, such as on a repeated Escape...
    function closed() {
        if (open && !dialog?.open) onclose();
    }

    function closeOnBackdrop(event: MouseEvent) {
        if (event.target === dialog) onclose();
    }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
    bind:this={dialog}
    aria-labelledby={labelledby}
    oncancel={cancel}
    onclose={closed}
    onclick={closeOnBackdrop}
    class={['bg-panel text-fg border-line backdrop:bg-panel/75 p-0', className]}
>
    {#if open}
        {@render children()}
    {/if}
</dialog>
