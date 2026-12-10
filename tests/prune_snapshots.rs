use app::models::PriceSnapshot;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Dates;

#[laravel::test]
async fn pruning_deletes_only_history_older_than_30_days(app: Application) -> laravel::Result<()> {
    let old = create!(PriceSnapshot::factory() { captured_at: laravel::now().minus(31.days()) }).await?;
    let recent = create!(PriceSnapshot::factory() { captured_at: laravel::now().minus(29.days()) }).await?;

    app::console::prune_snapshots().await?;

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;

    Ok(())
}
