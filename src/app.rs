use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{cache, db};

async fn homepage() -> laravel::Result<laravel::view::View> {
    let report_count = cache::remember(crate::reports::COUNT_CACHE_KEY, 5.minutes(), async || {
        db::table("reports").count().await
    })
    .await?;
    let count_label = report_count_label(report_count);
    Ok(view("home", data! { count_label }))
}

fn report_count_label(count: u64) -> String {
    if count < 100 {
        "< 100".into()
    } else {
        format!("{}+", count / 100 * 100)
    }
}

#[test]
fn homepage_count_changes_at_each_hundred() {
    for (count, label) in [
        (0, "< 100"),
        (99, "< 100"),
        (100, "100+"),
        (199, "100+"),
        (200, "200+"),
        (999, "900+"),
        (1000, "1000+"),
        (1100, "1100+"),
    ] {
        assert_eq!(report_count_label(count), label);
    }
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_middleware(|middleware, config| {
            if let Some(proxies) = &config
                .section::<crate::config::services::ReportLimits>()
                .trusted_proxies
            {
                middleware.trust_proxies(proxies.split(',').map(str::trim).filter(|p| !p.is_empty()));
            }
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .routes(|route| {
                    route.get("/reports/new", crate::reports::create);
                    route.post("/reports", crate::reports::store);
                    route.get("/", homepage);
                    route.get("/findings", crate::findings::index);
                })
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
