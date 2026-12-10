use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("parcels", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("tracking_code").unique();
            table.string("receiver_name");
            table.string("receiver_email");
            table.string("destination");
            table.string("status").default("created");
            table.timestamps();
        })
        .await
}
