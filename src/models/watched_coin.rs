use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::PriceSnapshot;

#[model]
pub struct WatchedCoin {
    pub id: u64,
    pub coingecko_id: String,
    pub symbol: String,
    pub name: String,
    pub last_price: Decimal,
    pub price_change_24h: Option<Decimal>,
    pub last_price_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub snapshots: HasMany<PriceSnapshot>,
}

#[factory(WatchedCoin)]
pub struct WatchedCoinFactory;

impl WatchedCoinFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WatchedCoin> {
        create!(WatchedCoin {
            coingecko_id: fake.unique().alphanumeric(12).to_lowercase(),
            symbol: fake.alphanumeric(3).to_lowercase(),
            name: fake.word(),
            last_price: fake.decimal(1..=999_999, 2),
            last_price_at: laravel::now(),
        })
    }
}
