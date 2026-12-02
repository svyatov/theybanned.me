use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE report_submission_limits (ip_token bytea PRIMARY KEY, expires_at timestamptz NOT NULL);
        CREATE INDEX report_submission_limits_expires_at ON report_submission_limits (expires_at)")
        .unprepared().await?;
    Ok(())
}
