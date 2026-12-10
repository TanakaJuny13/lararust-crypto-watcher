export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

export interface Coin {
    id: number;
    coingecko_id: string;
    symbol: string;
    name: string;
    last_price: `${number}`;
    price_change_24h: `${number}` | null;
    last_price_at: string | null;
    sparkline: `${number}`[];
}
