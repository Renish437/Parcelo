use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("users", |_table| {
        _table.string("api_token").nullable();
    }).await
}
