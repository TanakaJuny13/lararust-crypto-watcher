<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import { addCoinPanel } from '@/lib/add-coin.svelte';

    import Button from './Button.svelte';
    import Input from './Input.svelte';
    import SidePanel from './SidePanel.svelte';

    function close() {
        addCoinPanel.open = false;
    }
</script>

<SidePanel open={addCoinPanel.open} onclose={close} title="Add coin">
    <Form action="/watchlist" method="post" onSuccess={close} options={{ preserveScroll: true }} class="flex h-full flex-col">
        {#snippet children({ errors, processing })}
            <div class="grow p-4">
                <Input
                    name="coingecko_id"
                    label="CoinGecko ID"
                    placeholder="bitcoin"
                    autocomplete="off"
                    autocapitalize="none"
                    spellcheck={false}
                    required
                    autofocus
                    class="font-mono"
                    error={errors.coingecko_id}
                    hint="The last part of the coin's page address on CoinGecko, such as bitcoin or shiba-inu."
                />
            </div>
            <div class="border-line flex justify-end gap-2 border-t p-4">
                <Button onclick={close}>Cancel</Button>
                <Button type="submit" variant="primary" loading={processing}>Add</Button>
            </div>
        {/snippet}
    </Form>
</SidePanel>
