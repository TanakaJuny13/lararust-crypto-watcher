<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    interface Props {
        error: { status: number; message: string };
    }

    let { error }: Props = $props();
</script>

<main class="flex min-h-dvh flex-col items-center justify-center gap-3 p-4 text-center">
    <p class="text-fg-muted font-mono text-4xl tabular-nums">{error.status}</p>
    <h1 class="text-sm font-semibold">{error.message}</h1>
    <Link href="/" class="text-accent underline-offset-4 hover:underline">Back to watchlist</Link>
</main>
