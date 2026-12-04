use laravel::{http::client, testing::prelude::*};
use serde_json::{Value, json};

const SITEVERIFY: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

fn verified_widget() -> client::HttpFake {
    client::fake().with(
        SITEVERIFY,
        json!({"success": true, "action": "submit_report", "hostname": "test.example"}),
    )
}

fn report() -> Value {
    json!({
        "cf-turnstile-response": "test-token",
        "submission_key": "11111111-1111-4111-8111-111111111111",
        "answers": {
            "company": "OpenAI (ChatGPT)", "action": "Both apply",
            "incident_month": "2026-03", "incident_count": 1, "reason": ["Account security"],
            "appeal": "Yes", "account_age": "1–4 months", "price": "Pay as you go",
            "access": ["Website", "Mobile app", "Native coding tool", "Third-party coding tool"], "purpose": ["Education or study"],
            "weekly_limit_count_4_weeks": "2-3", "residence": "AM", "location": "GE",
            "document_submitted": "No", "card_used": "Yes", "card_country": "CA", "vpn": "No"
        }
    })
}

#[laravel::test]
async fn verification_is_required_before_saving_or_claiming_the_limit(app: Application) {
    let mut missing = report();
    missing.as_object_mut().unwrap().remove("cf-turnstile-response");
    app.post("/reports").json(missing).await.assert_unprocessable();
    for result in [
        json!({"success": false, "error-codes": ["timeout-or-duplicate"]}),
        json!({"success": true, "action": "different", "hostname": "test.example"}),
        json!({"success": true, "action": "submit_report", "hostname": "other.example"}),
    ] {
        let _verification = client::fake().with(SITEVERIFY, result);
        app.post("/reports").json(report()).await.assert_status(403);
    }
    let _verification = client::fake().with(SITEVERIFY, client::failed_connection());
    app.post("/reports").json(report()).await.assert_status(503);
    app.assert_database_count("reports", 0).await;
    app.assert_database_count("report_submission_limits", 0).await;
}

#[laravel::test]
async fn homepage_updates_the_cached_count_at_one_hundred(app: Application) -> laravel::Result<()> {
    let _verification = verified_widget();
    laravel::db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT min(id) FROM companies), 'AM', 'AM', '2026-02-01', 1,
                1, 1, 1, 1, false, false FROM generate_series(1,99)"
    )
    .insert()
    .await?;
    app.get("/").await.assert_see_html("&lt; 100 reports received");
    app.post("/reports").json(report()).await.assert_created();
    app.get("/")
        .await
        .assert_see_html("100+ reports received")
        .assert_see_html(r#"<a href="/findings">Explore findings</a>"#)
        .assert_dont_see("100 reports received");
    Ok(())
}

#[laravel::test]
async fn hidden_or_unknown_answers_cannot_replace_required_answers(app: Application) {
    for (required, unexpected, value) in [
        ("card_country", "vpn_country", json!("CA")),
        ("reason", "refund", json!("No refund")),
        ("appeal", "company_name", json!("Example")),
        (
            "document_submitted",
            "documents",
            json!([{"type":"Passport","issuing_country":"CA"}]),
        ),
        ("incident_count", "unrecognized_field", json!(1)),
    ] {
        let mut body = report();
        body["answers"].as_object_mut().unwrap().remove(required);
        body["answers"][unexpected] = value;
        app.post("/reports").json(body).await.assert_unprocessable();
    }
    app.assert_database_count("reports", 0).await;
}

#[laravel::test]
async fn all_applicable_followups_are_required_together(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    let answers = &mut body["answers"];
    answers["company"] = json!("Another company");
    answers["company_name"] = json!("Example");
    answers["price"] = json!("$300+");
    answers["refund"] = json!("No refund");
    answers["vpn"] = json!("Yes");
    answers["vpn_type"] = json!("A VPN I set up myself");
    answers["vpn_country"] = json!("DE");
    answers["document_submitted"] = json!("Yes");
    answers["documents"] = json!([{"type":"Passport","issuing_country":"FR"}]);
    for field in body["answers"].as_object().unwrap().keys() {
        let mut incomplete = body.clone();
        incomplete["answers"].as_object_mut().unwrap().remove(field);
        app.post("/reports").json(incomplete).await.assert_unprocessable();
    }
    app.assert_database_count("reports", 0).await;
    app.post("/reports").json(body).await.assert_created();
    app.assert_database_count("reports", 1).await;
    app.assert_database_has(
        "reports",
        json!({
            "action": 3, "reason": 2, "appeal": 1,
            "price": 5, "refund": 3, "account_age": 2, "weekly_limit_count_4_weeks": 2,
            "residence": "AM", "location": "GE", "card_country": "CA", "vpn_country": "DE",
            "vpn": true, "vpn_type": 2, "card_used": true, "document_submitted": true,
            "document_type": 1, "document_issuing_country": "FR", "incident_count": 1
        }),
    )
    .await;
}

#[laravel::test]
async fn incident_count_requires_a_positive_whole_number(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"].as_object_mut().unwrap().remove("incident_count");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    for invalid in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!("2"),
        json!(9_007_199_254_740_992u64),
    ] {
        body["answers"]["incident_count"] = invalid;
        app.post("/reports").json(body.clone()).await.assert_unprocessable();
    }
    body["answers"]["incident_count"] = json!(3);
    app.post("/reports").json(body).await.assert_created();
}

#[laravel::test]
async fn verification_accepts_exactly_one_document_with_a_type_and_issuer(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["document_submitted"] = json!("Yes");
    for invalid in [
        json!([]),
        json!([{"type":"Passport","issuing_country":"CA"},{"type":"Residence permit or card","issuing_country":"DE"}]),
        json!([{"type":"Passport"}]),
        json!([{"type":"Passport","issuing_country":"XX"}]),
        json!([{"type":"Unknown","issuing_country":"CA"}]),
    ] {
        body["answers"]["documents"] = invalid;
        app.post("/reports").json(body.clone()).await.assert_unprocessable();
    }
    body["answers"]["documents"] = json!([{"type":"Passport","issuing_country":"CA"}]);
    app.post("/reports").json(body.clone()).await.assert_created();
    body["answers"]["document_submitted"] = json!("No");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["action"] = json!("My account is suspended or closed");
    body["answers"].as_object_mut().unwrap().remove("documents");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"].as_object_mut().unwrap().remove("document_submitted");
    app.post("/reports").json(body).await.assert_created();
}

#[laravel::test]
async fn card_country_applies_only_if_a_card_was_used(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["card_used"] = json!("No");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"].as_object_mut().unwrap().remove("card_country");
    app.post("/reports").json(body.clone()).await.assert_created();
    body["answers"]["card_used"] = json!("Yes");
    app.post("/reports").json(body).await.assert_unprocessable();
}

#[laravel::test]
async fn subscription_refund_is_required_only_for_subscription_plans(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["price"] = json!("≈ $20");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["refund"] = json!("I can’t confirm the refund status");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["refund"] = json!("No subscription payment was made");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["refund"] = json!("Partial refund received");
    app.post("/reports").json(body.clone()).await.assert_created();
    for price in ["Free or free trial", "Pay as you go", "I don’t know"] {
        body["answers"]["price"] = json!(price);
        app.post("/reports").json(body.clone()).await.assert_unprocessable();
        let mut without_refund = body.clone();
        without_refund["answers"].as_object_mut().unwrap().remove("refund");
        app.post("/reports").json(without_refund).await.assert_created();
    }
}

#[laravel::test]
async fn access_requires_at_least_one_distinct_listed_method(app: Application) {
    for invalid in [
        json!([]),
        json!(["Website", "Website"]),
        json!(["Another way"]),
        json!(["I don’t remember"]),
    ] {
        let mut body = report();
        body["answers"]["access"] = invalid;
        app.post("/reports").json(body).await.assert_unprocessable();
    }
    app.assert_database_count("reports", 0).await;
}

#[laravel::test]
async fn purpose_allows_one_to_three_distinct_activities(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    for invalid in [
        json!([]),
        json!(["Personal tasks", "Personal tasks"]),
        json!(["Unknown activity"]),
        json!([
            "Personal tasks",
            "Education or study",
            "Cybersecurity",
            "Software development"
        ]),
    ] {
        body["answers"]["purpose"] = invalid;
        app.post("/reports").json(body.clone()).await.assert_unprocessable();
    }
    body["answers"]["purpose"] = json!(["Personal tasks", "Education or study", "Cybersecurity"]);
    app.post("/reports").json(body).await.assert_created();
}

#[laravel::test]
async fn suspension_reason_depends_on_the_account_action(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["action"] = json!("I have to complete verification before I can use the service");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"].as_object_mut().unwrap().remove("reason");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"].as_object_mut().unwrap().remove("appeal");
    app.post("/reports").json(body.clone()).await.assert_created();
    body["answers"]["action"] = json!("Both apply");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["action"] = json!("My account is suspended or closed");
    body["answers"].as_object_mut().unwrap().remove("document_submitted");
    app.post("/reports").json(body).await.assert_unprocessable();
}

#[laravel::test]
async fn multiple_company_reasons_are_rejected(app: Application) {
    let mut body = report();
    body["answers"]["reason"] = json!(["Account security", "Usage policy"]);
    app.post("/reports").json(body).await.assert_unprocessable();
    app.assert_database_count("reports", 0).await;
}

#[laravel::test]
async fn a_failed_report_insert_rolls_back_the_ip_claim(app: Application) -> laravel::Result<()> {
    let _verification = verified_widget();
    laravel::db::query!("ALTER TABLE reports ADD CONSTRAINT simulate_save_failure CHECK (incident_count <> 1)")
        .statement()
        .await?;
    let mut body = report();
    app.post("/reports").json(body.clone()).await.assert_status(500);
    app.assert_database_count("report_submission_limits", 0).await;
    body["answers"]["incident_count"] = json!(2);
    app.post("/reports").json(body).await.assert_created();
    Ok(())
}

#[laravel::test]
async fn simultaneous_reports_from_one_ip_save_one_report(app: Application) {
    let _verification = verified_widget();
    let mut first = report();
    first["answers"]["company"] = json!("Another company");
    first["answers"]["company_name"] = json!("First write-in");
    let mut second = first.clone();
    second["submission_key"] = json!("22222222-2222-4222-8222-222222222222");
    second["answers"]["company_name"] = json!("Second write-in");
    let (a, b) = tokio::join!(async { app.post("/reports").json(first).await }, async {
        app.post("/reports").json(second).await
    });
    let (saved, blocked) = if a.status().as_u16() == 201 { (a, b) } else { (b, a) };
    saved.assert_created();
    blocked.assert_status(429);
    let seconds: i32 = blocked.header("retry-after").unwrap().parse().unwrap();
    assert!((86_390..=86_400).contains(&seconds));
    app.assert_database_count("companies", 6).await;
    app.assert_database_count("report_submission_limits", 1).await;
    app.assert_database_count("reports", 1).await;
}

#[laravel::test]
async fn the_ip_limit_survives_retries_and_expires_before_cleanup(app: Application) -> laravel::Result<()> {
    let _verification = verified_widget();
    let first = report();
    let mut second = first.clone();
    second["submission_key"] = json!("22222222-2222-4222-8222-222222222222");
    app.post("/reports").json(first.clone()).await.assert_created();
    app.post("/reports").json(first).await.assert_created();
    app.post("/reports").json(second.clone()).await.assert_status(429);
    app.get("/reports/new")
        .await
        .assert_ok()
        .assert_see("24 hours")
        .assert_dont_see("data-companies");
    app.get("/reports/new")
        .with_ip([192, 0, 2, 7])
        .await
        .assert_ok()
        .assert_see("data-companies");
    laravel::db::query!("UPDATE report_submission_limits SET expires_at = now() + interval '80 seconds'")
        .update()
        .await?;
    app.get("/reports/new").await.assert_see("2 minutes");
    laravel::db::query!("UPDATE report_submission_limits SET expires_at = now()")
        .update()
        .await?;
    app.get("/reports/new").await.assert_see("data-companies");
    app.post("/reports").json(second).await.assert_created();
    app.assert_database_count("reports", 2).await;
    app.assert_database_count("report_submission_limits", 1).await;
    Ok(())
}

#[laravel::test]
async fn repeated_submission_saves_one_report(app: Application) {
    let _verification = verified_widget();
    let body = report();
    app.post("/reports").json(body.clone()).await.assert_created();
    let mut retry = body;
    retry["answers"]["company"] = json!("Anthropic (Claude)");
    retry["answers"]["access"] = json!(["Third-party integration"]);
    retry["answers"]["purpose"] = json!(["Cybersecurity"]);
    app.post("/reports").json(retry).await.assert_created();
    app.assert_database_count("reports", 1).await;
    let row = laravel::db::query!(
        "SELECT incident_month::text AS month FROM reports
        WHERE company_id = 2 AND vpn_country IS NULL AND document_type IS NULL AND refund IS NULL"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(row.try_get::<String>("month").unwrap(), "2026-03-01");
    app.assert_database_count("report_access", 4).await;
    for code in 1..=4 {
        app.assert_database_has("report_access", json!({"choice_code": code}))
            .await;
    }
    app.assert_database_count("report_purposes", 1).await;
    app.assert_database_has("report_purposes", json!({"choice_code": 6}))
        .await;
}

#[laravel::test]
async fn write_ins_share_an_id_and_become_selectable_after_verification(app: Application) -> laravel::Result<()> {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["company"] = json!("Another company");
    body["answers"]["company_name"] = json!("Example Labs");
    app.post("/reports").json(body.clone()).await.assert_created();
    let row = laravel::db::query!("SELECT id FROM companies WHERE name = 'Example Labs' AND verified_at IS NULL")
        .select_one()
        .await?
        .unwrap();
    let id: i32 = row.try_get("id")?;
    app.assert_database_has("reports", json!({"company_id": id})).await;
    body["answers"]["company_name"] = json!("Unused retry");
    app.post("/reports").json(body.clone()).await.assert_created();
    app.assert_database_missing("companies", json!({"name": "Unused retry"}))
        .await;
    body["submission_key"] = json!("22222222-2222-4222-8222-222222222222");
    body["answers"]["company_name"] = json!("  EXAMPLE LABS  ");
    app.post("/reports")
        .with_ip([192, 0, 2, 2])
        .json(body.clone())
        .await
        .assert_created();
    app.assert_database_count("companies", 6).await;
    body["submission_key"] = json!("33333333-3333-4333-8333-333333333333");
    body["answers"]["company"] = json!(id);
    body["answers"].as_object_mut().unwrap().remove("company_name");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    app.get("/reports/new")
        .await
        .assert_ok()
        .assert_dont_see("Example Labs");
    laravel::db::query!("UPDATE companies SET verified_at = now() WHERE id = {id}")
        .update()
        .await?;
    app.get("/reports/new")
        .with_ip([192, 0, 2, 3])
        .await
        .assert_ok()
        .assert_see("Example Labs");
    app.post("/reports")
        .with_ip([192, 0, 2, 3])
        .json(body)
        .await
        .assert_created();
    let count = laravel::db::query!("SELECT count(*) AS total FROM reports WHERE company_id = {id}")
        .select_one()
        .await?
        .unwrap();
    assert_eq!(count.try_get::<i64>("total")?, 3);
    Ok(())
}

#[laravel::test]
async fn vpn_and_unlisted_company_require_their_followups(app: Application) {
    let _verification = verified_widget();
    let mut body = report();
    body["answers"]["vpn"] = json!("Yes");
    body["answers"]["company"] = json!("Another company");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["company_name"] = json!("Example");
    body["answers"]["vpn_type"] = json!("A VPN I set up myself");
    body["answers"]["vpn_country"] = json!("I don’t know");
    app.post("/reports").json(body.clone()).await.assert_unprocessable();
    body["answers"]["vpn_country"] = json!("DE");
    app.post("/reports").json(body.clone()).await.assert_created();
    body["answers"]["vpn"] = json!("No");
    app.post("/reports").json(body).await.assert_unprocessable();
    app.assert_database_count("reports", 1).await;
}
