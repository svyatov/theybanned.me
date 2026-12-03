use laravel::testing::prelude::*;

#[laravel::test]
async fn the_homepage_invites_anonymous_reports_without_a_session(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"<link rel="canonical" href="https://theybanned.me/">"#)
        .assert_see("Locked out of an AI service?")
        .assert_see_html("<a class=\"report-link\" href=\"/reports/new\">Report anonymously</a>")
        .assert_header_missing("set-cookie");
}

#[laravel::test]
async fn the_questionnaire_explains_its_purpose_before_javascript_loads(app: Application) {
    app.get("/reports/new")
        .await
        .assert_ok()
        .assert_see_html(r#"<link rel="canonical" href="https://theybanned.me/reports/new">"#)
        .assert_see_html(r#"<meta name="description" content="Submit an anonymous report"#)
        .assert_see_html("<h1>Report an AI account ban or verification request</h1>")
        .assert_see("Loading questionnaire")
        .assert_see("Microsoft (Copilot)")
        .assert_see("Enable JavaScript to complete the questionnaire.");
}

#[laravel::test]
async fn the_demo_endpoint_is_removed_and_the_health_check_is_available(app: Application) {
    app.get("/api/version").await.assert_not_found();
    app.get("/up").await.assert_ok();
}
