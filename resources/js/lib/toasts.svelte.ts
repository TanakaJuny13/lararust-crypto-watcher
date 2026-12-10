export interface ToastMessage {
    id: number;
    tone: 'success' | 'error';
    message: string;
}

let nextId = 0;

export const toasts = $state<ToastMessage[]>([]);

export function notify(tone: ToastMessage['tone'], message: string) {
    const id = ++nextId;

    toasts.push({ id, tone, message });
    setTimeout(() => dismiss(id), 5000);
}

export function dismiss(id: number) {
    const index = toasts.findIndex((toast) => toast.id === id);

    if (index !== -1) toasts.splice(index, 1);
}
