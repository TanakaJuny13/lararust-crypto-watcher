import { page } from '@inertiajs/svelte';

import type { AuthUser } from '@/types';

export function appName(): string {
    return String(page.props.name ?? '');
}

export function currentUser(): AuthUser | null {
    const auth = page.props.auth as { user: AuthUser | null } | undefined;

    return auth?.user ?? null;
}
