use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn report() -> Value {
    json!({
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
    app.assert_database_count("ban_reports", 0).await;
}

#[laravel::test]
async fn all_applicable_followups_are_required_together(app: Application) {
    let mut body = report();
    let answers = &mut body["answers"];
    answers["company"] = json!("Another company");
    answers["company_name"] = json!("Example");
    answers["price"] = json!("$300+");
    answers["refund"] = json!("No refund");
    answers["vpn"] = json!("Yes");
    answers["vpn_type"] = json!("A VPN I set up myself");
    answers["vpn_country"] = json!("GE");
    answers["document_submitted"] = json!("Yes");
    answers["documents"] = json!([{"type":"Passport","issuing_country":"CA"}]);
    for field in body["answers"].as_object().unwrap().keys() {
        let mut incomplete = body.clone();
        incomplete["answers"].as_object_mut().unwrap().remove(field);
        app.post("/reports").json(incomplete).await.assert_unprocessable();
    }
    app.assert_database_count("ban_reports", 0).await;
    app.post("/reports").json(body).await.assert_created();
    app.assert_database_count("ban_reports", 1).await;
}

#[laravel::test]
async fn incident_count_requires_a_positive_whole_number(app: Application) {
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
    app.assert_database_count("ban_reports", 0).await;
}

#[laravel::test]
async fn purpose_allows_one_to_three_distinct_activities(app: Application) {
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
    app.assert_database_count("ban_reports", 0).await;
}

#[laravel::test]
async fn repeated_submission_saves_one_report(app: Application) {
    let body = report();
    for _ in 0..2 {
        app.post("/reports").json(body.clone()).await.assert_created();
    }
    app.assert_database_count("ban_reports", 1).await;
}

#[laravel::test]
async fn vpn_and_unlisted_company_require_their_followups(app: Application) {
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
    app.assert_database_count("ban_reports", 1).await;
}
