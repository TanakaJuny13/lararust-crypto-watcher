<script lang="ts">
    import CircleCheck from '@lucide/svelte/icons/circle-check';
    import CircleX from '@lucide/svelte/icons/circle-x';
    import X from '@lucide/svelte/icons/x';

    import type { ToastMessage } from '@/lib/toasts.svelte';

    interface Props {
        toast: ToastMessage;
        ondismiss: () => void;
    }

    let { toast, ondismiss }: Props = $props();
</script>

<div
    role={toast.tone === 'error' ? 'alert' : 'status'}
    class="bg-raised border-line pointer-events-auto flex w-72 max-w-full items-start gap-2 rounded-md border p-3"
>
    {#if toast.tone === 'error'}
        <CircleX class="text-danger mt-px size-4 shrink-0" aria-hidden="true" />
    {:else}
        <CircleCheck class="text-accent mt-px size-4 shrink-0" aria-hidden="true" />
    {/if}
    <p class="grow">{toast.message}</p>
    <button type="button" onclick={ondismiss} aria-label="Dismiss" class="text-fg-muted hover:text-fg rounded-sm">
        <X class="size-4" aria-hidden="true" />
    </button>
</div>
