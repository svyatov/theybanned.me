use laravel::{db, testing::prelude::*};

#[laravel::test]
async fn cleanup_only_deletes_expired_tokens(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO report_submission_limits VALUES
        ('expired', now()), ('active', now() + interval '1 hour')"
    )
    .insert()
    .await?;
    app::report_limits::prune().await?;
    app.assert_database_count("report_submission_limits", 1).await;
    assert!(
        db::query!("SELECT 1 FROM report_submission_limits WHERE ip_token = 'active'")
            .select_one()
            .await?
            .is_some()
    );
    Ok(())
}
