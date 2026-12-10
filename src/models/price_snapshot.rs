use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::WatchedCoin;

#[model]
pub struct PriceSnapshot {
    pub id: u64,
    pub watched_coin_id: u64,
    pub price: Decimal,
    pub captured_at: Timestamp,

    #[belongs_to]
    pub watched_coin: BelongsTo<WatchedCoin>,
}

#[factory(PriceSnapshot)]
pub struct PriceSnapshotFactory;

impl PriceSnapshotFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PriceSnapshot> {
        create!(PriceSnapshot {
            watched_coin: WatchedCoin::factory(),
            price: fake.decimal(1..=999_999, 2),
            captured_at: laravel::now(),
        })
    }
}
