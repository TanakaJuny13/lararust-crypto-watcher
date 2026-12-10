use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("watched_coins", |table| {
            table.id();
            table.string("coingecko_id").unique();
            table.string("symbol");
            table.string("name");
            // Text, because SQLite stores a `decimal` column as a float...
            table.string("last_price");
            table.string("price_change_24h").nullable();
            table.timestamp("last_price_at").nullable();
            table.timestamps();
        })
        .await
}
