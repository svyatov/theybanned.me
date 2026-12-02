use std::net::IpAddr;

use laravel::db;
use ring::hmac;

pub(crate) fn token(ip: IpAddr) -> laravel::Result<Vec<u8>> {
    let config = laravel::config();
    let secret = &config.section::<crate::config::services::ReportLimits>().secret;
    if secret.len() < 32 {
        return Err(laravel::Error::msg(
            "REPORT_LIMIT_SECRET must contain at least 32 bytes",
        ));
    }
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    let tag = match ip.to_canonical() {
        IpAddr::V4(ip) => hmac::sign(&key, &ip.octets()),
        IpAddr::V6(ip) => hmac::sign(&key, &ip.octets()),
    };
    Ok(tag.as_ref().to_vec())
}

pub(crate) async fn remaining(token: &[u8]) -> laravel::Result<i32> {
    let row = db::query!(
        "SELECT ceil(extract(epoch FROM expires_at - statement_timestamp()))::int AS seconds
        FROM report_submission_limits WHERE ip_token = {token} AND expires_at > statement_timestamp()"
    )
    .select_one()
    .await?;
    Ok(match row {
        Some(row) => row.try_get("seconds")?,
        None => 0,
    })
}

pub(crate) async fn claim(tx: &mut db::AnyTransaction<'_>, token: &[u8]) -> laravel::Result<()> {
    let claimed = db::query!(
        tx,
        "INSERT INTO report_submission_limits (ip_token, expires_at)
        VALUES ({token}, clock_timestamp() + interval '24 hours')
        ON CONFLICT (ip_token) DO UPDATE SET expires_at = clock_timestamp() + interval '24 hours'
        WHERE report_submission_limits.expires_at <= clock_timestamp() RETURNING 1"
    )
    .select_one()
    .await?;
    if claimed.is_none() {
        // The upsert holds the conflicting row lock until this transaction ends.
        let row = db::query!(
            tx,
            "SELECT greatest(1, ceil(extract(epoch FROM expires_at - clock_timestamp())))::int AS seconds
            FROM report_submission_limits WHERE ip_token = {token}"
        )
        .select_one()
        .await?
        .expect("locked limit");
        let seconds: i32 = row.try_get("seconds")?;
        return Err(laravel::abort(429).with_header("retry-after", seconds.to_string()));
    }
    Ok(())
}

pub async fn prune() -> laravel::Result<()> {
    db::query!("DELETE FROM report_submission_limits WHERE expires_at <= statement_timestamp()")
        .delete()
        .await?;
    Ok(())
}
