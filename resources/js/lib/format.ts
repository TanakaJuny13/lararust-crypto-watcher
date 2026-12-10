const rupiah = new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
    maximumFractionDigits: 8,
});

const relative = new Intl.RelativeTimeFormat('en', { numeric: 'always', style: 'short' });

export function formatRupiah(price: `${number}`): string {
    return rupiah.format(price);
}

export function timeAgo(timestamp: string, now: number): string {
    const minutes = Math.floor((now - Date.parse(timestamp)) / 60_000);

    if (minutes < 1) return 'just now';
    if (minutes < 60) return relative.format(-minutes, 'minute');
    if (minutes < 60 * 24) return relative.format(-Math.floor(minutes / 60), 'hour');

    return relative.format(-Math.floor(minutes / (60 * 24)), 'day');
}
