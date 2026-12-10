<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import ChartLine from '@lucide/svelte/icons/chart-line';

    import Button from '@/components/Button.svelte';
    import Input from '@/components/Input.svelte';
    import { appName } from '@/lib/shared';
</script>

<main class="flex min-h-dvh items-center justify-center p-4">
    <div class="border-line bg-panel flex w-full max-w-sm flex-col gap-5 rounded-md border p-6">
        <div class="flex flex-col gap-1">
            <p class="flex items-center gap-2 text-sm font-semibold">
                <ChartLine class="text-accent size-4" aria-hidden="true" />
                {appName()}
            </p>
            <h1 class="text-fg-muted">Log in to your watchlist</h1>
        </div>

        <Form action="/login" method="post" resetOnError={['password']} class="flex flex-col gap-4">
            {#snippet children({ errors, processing })}
                <Input name="email" type="email" label="Email" autocomplete="username" required error={errors.email} />
                <Input
                    name="password"
                    type="password"
                    label="Password"
                    autocomplete="current-password"
                    required
                    error={errors.password}
                />
                <label class="flex items-center gap-2">
                    <input type="checkbox" name="remember" class="accent-accent size-3.5" />
                    Remember me
                </label>
                <Button type="submit" variant="primary" loading={processing}>Log in</Button>
            {/snippet}
        </Form>
    </div>
</main>
