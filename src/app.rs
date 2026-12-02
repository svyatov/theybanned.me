use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::view::Html;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .routes(|route| {
                    route.get("/", async || Html::raw(include_str!("../resources/views/home.html")));
                })
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
