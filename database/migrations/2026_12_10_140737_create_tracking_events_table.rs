use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tracking_events", |table| {
            table.id();
            table.foreign_id("parcel_id").constrained().cascade_on_delete();
            table.string("status");
            table.string("location");
            table.timestamps();
        })
        .await
}
