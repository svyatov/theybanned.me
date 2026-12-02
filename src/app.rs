use laravel::Application;
use laravel::foundation::ApplicationBuilder;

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
                    route.view("/", "home");
                })
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
