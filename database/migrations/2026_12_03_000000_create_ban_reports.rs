use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ban_reports", |table| {
            table.id();
            table.string("submission_key").unique();
            table.jsonb("answers");
            table.timestamp("created_at").use_current();
        })
        .await
}
