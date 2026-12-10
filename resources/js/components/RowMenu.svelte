<script lang="ts">
    import Ellipsis from '@lucide/svelte/icons/ellipsis';
    import Trash from '@lucide/svelte/icons/trash';

    interface Props {
        label: string;
        onremove: () => void;
    }

    let { label, onremove }: Props = $props();

    const id = $props.id();

    let trigger = $state<HTMLButtonElement>();
    let menu = $state<HTMLDivElement>();

    // A popover sits above the page, so the table's scroll area can't clip it...
    function position(event: ToggleEvent) {
        if (event.newState !== 'open' || !trigger || !menu) return;

        const button = trigger.getBoundingClientRect();
        menu.style.top = `${button.bottom + 4}px`;
        menu.style.right = `${document.documentElement.clientWidth - button.right}px`;
    }

    function remove() {
        menu?.hidePopover();
        onremove();
    }
</script>

<button
    bind:this={trigger}
    type="button"
    popovertarget={id}
    aria-label={label}
    class="text-fg-muted hover:bg-line hover:text-fg rounded-sm p-1"
>
    <Ellipsis class="size-4" aria-hidden="true" />
</button>

<div
    bind:this={menu}
    {id}
    popover="auto"
    onbeforetoggle={position}
    class="bg-raised border-line text-fg fixed inset-auto m-0 min-w-32 rounded-md border p-1"
>
    <!-- svelte-ignore a11y_autofocus -->
    <button
        type="button"
        autofocus
        onclick={remove}
        class="text-danger hover:bg-line flex w-full items-center gap-2 rounded-sm px-2 py-1.5"
    >
        <Trash class="size-3.5" aria-hidden="true" />
        Remove
    </button>
</div>
