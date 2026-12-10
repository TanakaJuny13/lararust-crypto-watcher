<script lang="ts">
    interface Props {
        class?: string;
    }

    let { class: className }: Props = $props();
</script>

<span aria-hidden="true" class={['bg-raised block animate-pulse rounded-sm', className]}></span>
