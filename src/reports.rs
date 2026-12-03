use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use crate::{config::services::Turnstile, report_limits};
use laravel::db;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) const COUNT_CACHE_KEY: &str = "reports:count";

#[derive(Deserialize)]
struct Question {
    id: String,
    #[serde(default)]
    choices: HashMap<String, i16>,
    #[serde(rename = "maxSelections")]
    max_selections: Option<usize>,
}

static QUESTIONS: LazyLock<Vec<Question>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../resources/questionnaire.json")).unwrap());
static COUNTRIES: LazyLock<HashMap<String, serde::de::IgnoredAny>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../resources/countries.json")).unwrap());

#[derive(Serialize, db::FromRow)]
struct CompanyChoice {
    id: i32,
    name: String,
}

pub async fn create(request: Request) -> laravel::Result<laravel::view::View> {
    let seconds = report_limits::remaining(&report_limits::token(request.ip())?).await?;
    if seconds > 0 {
        let (unit, size) = if seconds >= 3600 {
            ("hour", 3600)
        } else {
            ("minute", 60)
        };
        let count = (seconds + size - 1) / size;
        let wait = format!("{count} {unit}{}", if count == 1 { "" } else { "s" });
        return Ok(view("questionnaire", data! { seconds => seconds, wait => wait })
            .with_header("retry-after", seconds.to_string())
            .with_header("cache-control", "private, no-store"));
    }
    let companies = db::query!("SELECT id, name FROM companies WHERE verified_at IS NOT NULL ORDER BY id")
        .select_as::<CompanyChoice>()
        .await?;
    let config = laravel::config();
    let turnstile = config.section::<Turnstile>();
    let site_key = if turnstile.secret_key.is_empty() {
        ""
    } else {
        &turnstile.site_key
    };
    Ok(
        view("questionnaire", data! { companies => companies, site_key => site_key })
            .with_header("cache-control", "private, no-store"),
    )
}

#[test]
fn choice_codes_are_unique_within_each_question() {
    for question in QUESTIONS.iter() {
        let codes: HashSet<_> = question.choices.values().collect();
        assert_eq!(
            codes.len(),
            question.choices.len(),
            "Duplicate choice code in {}",
            question.id
        );
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct Submission {
    #[validate(required, uuid)]
    submission_key: String,
    #[validate(required, max_length(2048))]
    #[serde(rename = "cf-turnstile-response")]
    turnstile_token: String,
    answers: Value,
}

pub async fn store(input: ValidRequest<Submission>) -> laravel::Result<(StatusCode, &'static str)> {
    let (form, request) = input.into_parts();
    if let Err(field) = validate_answers(&form.answers) {
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, field));
    }
    let config = laravel::config();
    let turnstile = config.section::<Turnstile>();
    let unavailable = (StatusCode::SERVICE_UNAVAILABLE, "Human verification is unavailable");
    if turnstile.secret_key.is_empty() || turnstile.site_key.is_empty() {
        return Ok(unavailable);
    }
    let verification = laravel::http::client::post("https://challenges.cloudflare.com/turnstile/v0/siteverify")
        .timeout(8.seconds())
        .json(serde_json::json!({ "secret": turnstile.secret_key, "response": form.turnstile_token }))
        .await;
    let Some(result) = verification
        .ok()
        .filter(|r| r.successful())
        .and_then(|r| r.json::<Value>().ok())
    else {
        return Ok(unavailable);
    };
    let hostname_allowed = result["hostname"].as_str().is_some_and(|hostname| {
        !hostname.is_empty() && turnstile.hostnames.split(',').any(|allowed| allowed.trim() == hostname)
    });
    if result["success"] != true || result["action"] != "submit_report" || !hostname_allowed {
        return Ok((StatusCode::FORBIDDEN, "Complete human verification again"));
    }
    if !save_report(
        &form.submission_key,
        &form.answers,
        &report_limits::token(request.ip())?,
    )
    .await?
    {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Select a listed company or enter its name",
        ));
    }
    if let Err(error) = laravel::cache::forget(COUNT_CACHE_KEY).await {
        eprintln!("Report saved, but the cached report count could not be cleared: {error}");
    }
    Ok((StatusCode::CREATED, "Report saved"))
}

async fn save_report(key: &str, answers: &Value, token: &[u8]) -> laravel::Result<bool> {
    db::transaction(async |tx| {
        // Serialize retries before a write-in can create a company for a losing submission.
        db::query!(
            tx,
            "SELECT pg_advisory_xact_lock(hashtextextended({key}::text::uuid::text, 0))"
        )
        .select()
        .await?;
        if db::query!(tx, "SELECT id FROM reports WHERE submission_key = {key}::text::uuid")
            .select_one()
            .await?
            .is_some()
        {
            return Ok(true);
        }
        let choice = &answers["company"];
        let row = if choice == "Another company" {
            let name = answers["company_name"].as_str().expect("validated company name");
            db::query!(
                tx,
                "INSERT INTO companies (name) VALUES (btrim({name}))
                ON CONFLICT (lower(btrim(name))) DO UPDATE SET name = companies.name RETURNING id"
            )
            .select_one()
            .await?
        } else {
            let id = choice.as_i64().and_then(|n| i32::try_from(n).ok());
            let name = choice.as_str();
            db::query!(
                tx,
                "SELECT id FROM companies WHERE verified_at IS NOT NULL AND (id = {id} OR name = {name})"
            )
            .select_one()
            .await?
        };
        let Some(row) = row else { return Ok(false) };
        report_limits::claim(tx, token).await?;
        insert_report(tx, key, answers, row.try_get("id")?).await?;
        Ok(true)
    })
    .await
}

async fn insert_report(
    tx: &mut db::AnyTransaction<'_>,
    key: &str,
    answers: &Value,
    company_id: i32,
) -> laravel::Result<()> {
    let code = |question: &str, value: &Value| {
        let label = value.as_str()?;
        QUESTIONS.iter().find(|q| q.id == question)?.choices.get(label).copied()
    };
    let selected = |field: &str| -> Vec<i16> {
        answers[field]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| code(field, value).expect("validated choice"))
            .collect()
    };
    let action = code("action", &answers["action"]);
    let reason = code("reason", &answers["reason"][0]);
    let appeal = code("appeal", &answers["appeal"]);
    let account_age = code("account_age", &answers["account_age"]);
    let price = code("price", &answers["price"]);
    let refund = code("refund", &answers["refund"]);
    let weekly_limit = code("weekly_limit_count_4_weeks", &answers["weekly_limit_count_4_weeks"]);
    let vpn_type = code("vpn_type", &answers["vpn_type"]);
    let document = &answers["documents"][0];
    let document_type = code("documents", &document["type"]);
    let issuer = document["issuing_country"].as_str();
    let submitted = answers["document_submitted"].as_str().map(|s| s == "Yes");
    let month = format!("{}-01", answers["incident_month"].as_str().unwrap());
    let count = answers["incident_count"].as_i64().unwrap();
    let residence = answers["residence"].as_str();
    let location = answers["location"].as_str();
    let card = answers["card_used"] == "Yes";
    let card_country = answers["card_country"].as_str();
    let vpn = answers["vpn"] == "Yes";
    let vpn_country = answers["vpn_country"].as_str();
    let access = selected("access");
    let purposes = selected("purpose");

    // Both child inserts read only the newly inserted parent. A retry yields zero rows.
    db::query!(
        tx,
        "WITH report AS (
        INSERT INTO reports (submission_key, company_id, action, incident_month,
            incident_count, reason, appeal, account_age, price, refund, weekly_limit_count_4_weeks,
            residence, location, document_submitted, document_type, document_issuing_country,
            card_used, card_country, vpn, vpn_type, vpn_country)
        VALUES ({key}::text::uuid, {company_id}, {action}, {month}::text::date,
            {count}, {reason}, {appeal}, {account_age}, {price}, {refund}, {weekly_limit},
            {residence}, {location}, {submitted}, {document_type}, {issuer},
            {card}, {card_country}, {vpn}, {vpn_type}, {vpn_country})
        ON CONFLICT (submission_key) DO NOTHING RETURNING id
    ), access_rows AS (
        INSERT INTO report_access (report_id, choice_code)
        SELECT id, choice FROM report, unnest(ARRAY[{...access}]::smallint[]) AS choice
    )
    INSERT INTO report_purposes (report_id, choice_code)
    SELECT id, choice FROM report, unnest(ARRAY[{...purposes}]::smallint[]) AS choice"
    )
    .insert()
    .await?;
    Ok(())
}

fn validate_answers(answers: &Value) -> Result<(), &'static str> {
    let fields = answers.as_object().ok_or("Invalid report")?;
    let vpn = answers["vpn"] == "Yes";
    let other = answers["company"] == "Another company";
    let verification = matches!(
        answers["action"].as_str(),
        Some("I have to complete verification before I can use the service" | "Both apply")
    );
    let documents = verification && answers["document_submitted"] == "Yes";
    let suspended = matches!(
        answers["action"].as_str(),
        Some("My account is suspended or closed" | "Both apply")
    );
    let active = QUESTIONS.iter().filter(|q| match q.id.as_str() {
        "vpn_type" | "vpn_country" => vpn,
        "refund" => matches!(answers["price"].as_str(), Some("≈ $20" | "≈ $100" | "≈ $200" | "$300+")),
        "card_country" => answers["card_used"] == "Yes",
        "document_submitted" => verification,
        "documents" => documents,
        "reason" | "appeal" => suspended,
        _ => true,
    });
    let expected: HashSet<_> = active
        .clone()
        .map(|q| q.id.as_str())
        .chain(other.then_some("company_name"))
        .collect();
    if expected != fields.keys().map(String::as_str).collect() {
        return Err("Unexpected or missing answers");
    }
    if other
        && !answers["company_name"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= 120 && !s.chars().any(char::is_control))
    {
        return Err("Enter a company name of up to 120 characters");
    }
    for q in active {
        let value = &answers[&q.id];
        let text = value.as_str().unwrap_or("");
        let valid = match q.id.as_str() {
            "company" => {
                value.as_i64().is_some_and(|n| n > 0 && i32::try_from(n).is_ok())
                    || value
                        .as_str()
                        .is_some_and(|s| !s.is_empty() && s.chars().count() <= 120)
            }
            "documents" => value.as_array().is_some_and(|items| {
                items.len() == 1
                    && items.iter().all(|doc| {
                        doc.as_object().is_some_and(|fields| fields.len() == 2)
                            && doc["type"].as_str().is_some_and(|s| q.choices.contains_key(s))
                            && doc["issuing_country"]
                                .as_str()
                                .is_some_and(|code| COUNTRIES.contains_key(code))
                    })
            }),
            "access" | "purpose" => {
                q.max_selections
                    .is_none_or(|max| value.as_array().is_some_and(|items| items.len() <= max))
                    && selections(value, |s| q.choices.contains_key(s))
            }
            "reason" => value
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0].as_str().is_some_and(|s| q.choices.contains_key(s))),
            "incident_month" => month_valid(text),
            "incident_count" => value.as_u64().is_some_and(|n| (1..=9_007_199_254_740_991).contains(&n)),
            "residence" | "location" | "card_country" | "vpn_country" => COUNTRIES.contains_key(text),
            _ => q.choices.contains_key(text),
        };
        if !valid {
            return Err("Select a valid answer for each question");
        }
    }
    Ok(())
}

fn selections(value: &Value, valid: impl Fn(&str) -> bool) -> bool {
    let Some(items) = value.as_array() else { return false };
    let mut seen = HashSet::new();
    !items.is_empty()
        && items
            .iter()
            .all(|item| item.as_str().is_some_and(|s| valid(s) && seen.insert(s)))
}

fn month_valid(value: &str) -> bool {
    let Some((year, month)) = value.split_once('-') else {
        return false;
    };
    year.len() == 4
        && year.bytes().all(|b| b.is_ascii_digit())
        && year != "0000"
        && month.len() == 2
        && month.bytes().all(|b| b.is_ascii_digit())
        && ("01"..="12").contains(&month)
        && value <= laravel::now().format("%Y-%m").to_string().as_str()
}
