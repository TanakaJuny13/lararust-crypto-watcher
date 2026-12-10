<script lang="ts" generics="Row extends { id: number }">
    import type { Snippet } from 'svelte';

    import Skeleton from './Skeleton.svelte';

    interface Column {
        label: string;
        class?: string;
        hideLabel?: boolean;
    }

    interface Props {
        label: string;
        columns: Column[];
        /** Leave undefined while the rows are loading. */
        rows: Row[] | undefined;
        cells: Snippet<[Row]>;
    }

    let { label, columns, rows, cells }: Props = $props();
</script>

<div class="border-line bg-panel min-h-0 overflow-auto rounded-md border">
    <table aria-label={label} aria-busy={rows === undefined} class="w-full border-separate border-spacing-0">
        <thead>
            <tr>
                {#each columns as column (column.label)}
                    <th
                        scope="col"
                        class={[
                            'bg-panel border-line text-fg-muted sticky top-0 z-10 h-9 border-b px-2 sm:px-3 text-left text-[11px] font-medium tracking-wide whitespace-nowrap uppercase',
                            column.class,
                        ]}
                    >
                        <span class={column.hideLabel ? 'sr-only' : undefined}>{column.label}</span>
                    </th>
                {/each}
            </tr>
        </thead>
        <tbody class="[&_td]:border-line [&_td]:h-10 [&_td]:border-b [&_td]:px-2 sm:[&_td]:px-3 [&_tr:last-child_td]:border-b-0">
            {#if rows === undefined}
                {#each { length: 4 }, index (index)}
                    <tr>
                        {#each columns as column (column.label)}
                            <td class={column.class}>
                                {#if !column.hideLabel}
                                    <Skeleton class="inline-block h-3 w-16" />
                                {/if}
                            </td>
                        {/each}
                    </tr>
                {/each}
            {:else}
                {#each rows as row (row.id)}
                    <tr class="hover:bg-raised">
                        {@render cells(row)}
                    </tr>
                {/each}
            {/if}
        </tbody>
    </table>
</div>
