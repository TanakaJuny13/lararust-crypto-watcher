import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

import AppLayout from './layouts/AppLayout.svelte';

void createInertiaApp({
    serverHead: true,
    layout: (name) => (name === 'Error' || name.startsWith('auth/') ? undefined : AppLayout),
    progress: {
        color: 'var(--color-accent)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
