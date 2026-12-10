use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_snapshots", |table| {
            table.id();
            table.foreign_id("watched_coin_id").constrained().cascade_on_delete();
            table.string("price");
            table.timestamp("captured_at");

            table.index(["watched_coin_id", "captured_at"]);
        })
        .await
}
