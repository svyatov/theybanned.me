use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO companies (name, verified_at) VALUES ('Microsoft (Copilot)', now())
        ON CONFLICT (lower(btrim(name))) DO UPDATE
        SET name = excluded.name, verified_at = coalesce(companies.verified_at, excluded.verified_at)",
    )
    .statement()
    .await?;
    Ok(())
}
