use std::collections::HashSet;
use std::sync::LazyLock;

use laravel::db::{self, values};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Question {
    id: String,
    #[serde(default)]
    choices: Vec<String>,
    #[serde(rename = "maxSelections")]
    max_selections: Option<usize>,
}

static QUESTIONS: LazyLock<Vec<Question>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../resources/questionnaire.json")).unwrap());
static COUNTRIES: LazyLock<HashSet<String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../resources/country-codes.json")).unwrap());

#[laravel::input]
#[validate(anyone)]
pub struct Submission {
    #[validate(required, uuid)]
    submission_key: String,
    answers: Value,
}

pub async fn store(Valid(form): Valid<Submission>) -> laravel::Result<(StatusCode, &'static str)> {
    if let Err(field) = validate_answers(&form.answers) {
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, field));
    }
    db::table("ban_reports")
        .insert_or_ignore([values! { submission_key: form.submission_key, answers: db::Json(form.answers) }])
        .await?;
    Ok((StatusCode::CREATED, "Report saved"))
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
    let skip_refund = !matches!(answers["price"].as_str(), Some("≈ $20" | "≈ $100" | "≈ $200" | "$300+"));
    let skip_card_country = answers["card_used"] != "Yes";
    let expected =
        QUESTIONS.len() - if vpn { 0 } else { 2 } - usize::from(skip_refund) - usize::from(skip_card_country)
            + usize::from(other)
            - usize::from(!verification)
            - usize::from(!documents)
            - 2 * usize::from(!suspended);
    if fields.len() != expected {
        return Err("Unexpected or missing answers");
    }
    if other
        && !answers["company_name"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= 120 && !s.chars().any(char::is_control))
    {
        return Err("Enter a company name of up to 120 characters");
    }
    for q in QUESTIONS.iter() {
        if (!vpn && matches!(q.id.as_str(), "vpn_type" | "vpn_country"))
            || (skip_refund && q.id == "refund")
            || (skip_card_country && q.id == "card_country")
            || (!verification && q.id == "document_submitted")
            || (!documents && q.id == "documents")
            || (!suspended && matches!(q.id.as_str(), "reason" | "appeal"))
        {
            continue;
        }
        let value = &answers[&q.id];
        let text = value.as_str().unwrap_or("");
        let valid = match q.id.as_str() {
            "documents" => value.as_array().is_some_and(|items| {
                items.len() == 1
                    && items.iter().all(|doc| {
                        doc.as_object().is_some_and(|fields| fields.len() == 2)
                            && q.choices.iter().any(|kind| doc["type"] == kind.as_str())
                            && doc["issuing_country"]
                                .as_str()
                                .is_some_and(|code| COUNTRIES.contains(code))
                    })
            }),
            "access" | "purpose" => {
                q.max_selections
                    .is_none_or(|max| value.as_array().is_some_and(|items| items.len() <= max))
                    && selections(value, |s| q.choices.iter().any(|choice| choice == s))
            }
            "reason" => value
                .as_array()
                .is_some_and(|a| a.len() == 1 && q.choices.iter().any(|v| a[0] == v.as_str())),
            "incident_month" => month_valid(text),
            "incident_count" => value.as_u64().is_some_and(|n| (1..=9_007_199_254_740_991).contains(&n)),
            "residence" | "location" | "card_country" | "vpn_country" => COUNTRIES.contains(text),
            _ => q.choices.iter().any(|v| v == text),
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
