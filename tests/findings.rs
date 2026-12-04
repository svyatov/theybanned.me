use laravel::{db, testing::prelude::*};

#[laravel::test]
async fn eighteen_reports_split_between_ineligible_groups_show_one_empty_state(
    app: Application,
) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), companies.id, location, location, '2026-02-01', 1, 1, 1, 1, 1, false, false
         FROM (VALUES ('OpenAI (ChatGPT)', 'AM'), ('Google (Gemini)', 'GE')) AS groups(name, location)
         JOIN companies USING (name) CROSS JOIN generate_series(1, 9)"
    )
    .insert()
    .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see("Still gathering reports")
        .assert_dont_see_html("<table")
        .assert_dont_see("18 reports")
        .assert_dont_see("9 reports");
    Ok(())
}

#[laravel::test]
async fn appeal_matrix_requires_ten_reports_in_all_nine_cells(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO reports(submission_key, company_id, location, residence, incident_month, incident_count,
         action, reason, appeal, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT min(id) FROM companies), 'AM', 'AM', '2026-02-01', 1,
                1, reason, appeal, 1, 1, 1, false, false FROM unnest(ARRAY[1, 7, 8]) reason,
                generate_series(1,3) appeal, generate_series(1,10 * appeal + reason - 1) n"
    )
    .insert()
    .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see_html(r#"<table class="appeal-matrix">"#)
        .assert_see_in_order(&[
            "Appealed",
            "Did not appeal",
            "No appeal option",
            "Reason given",
            "60 reports",
            "17%",
            "10 reports",
            "33%",
            "20 reports",
            "50%",
            "30 reports",
            "No reason given",
        ]);
    db::query!("UPDATE reports SET appeal = 2 WHERE id = (SELECT min(id) FROM reports WHERE reason=1 AND appeal=1)")
        .update()
        .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_dont_see_html(r#"<table class="appeal-matrix">"#);
    Ok(())
}

#[laravel::test]
async fn write_in_companies_share_one_publication_threshold(app: Application) -> laravel::Result<()> {
    db::query!("INSERT INTO companies (name) VALUES ('Example One'), ('Example Two')")
        .insert()
        .await?;
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), id, 'AM', 'AM', '2026-02-01', 1, 1, 1, 1, 1, false, false
         FROM companies CROSS JOIN generate_series(1, 5) WHERE name IN ('Example One', 'Example Two')"
    )
    .insert()
    .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see_html(r#"<th scope="row">Another company</th>"#)
        .assert_dont_see("Example One")
        .assert_dont_see("Example Two");
    db::query!("UPDATE companies SET verified_at = now() WHERE name = 'Example One'")
        .update()
        .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see("10 reports in locations shown")
        .assert_dont_see("Still gathering reports")
        .assert_dont_see("Reports of suspension or closure by company")
        .assert_dont_see_html(r#"<th scope="row">Another company</th>"#);
    Ok(())
}

#[laravel::test]
async fn findings_only_publish_eligible_locations_and_complete_action_breakdowns(
    app: Application,
) -> laravel::Result<()> {
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see("Still gathering reports")
        .assert_see_html(r#"<a class="report-link" href="/reports/new">Report anonymously</a>"#)
        .assert_dont_see_html("<table");
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT min(id) FROM companies), location, 'JP', month::date, 4,
                action, 1, 1, 1, false, false
         FROM (VALUES ('AM', '2025-12-01', 1, 10), ('AM', '2026-11-01', 2, 10), ('AM', '2026-11-01', 3, 10),
                      ('GB', '2026-01-01', 1, 10), ('CA', '2026-06-01', 1, 9),
                      ('CA', '2026-12-01', 1, 10), ('CA', '2018-11-01', 2, 10),
                      ('DE', '2026-07-01', 1, 11), ('DE', '2026-07-01', 2, 10), ('DE', '2026-07-01', 3, 9))
              AS groups(location, month, action, n) CROSS JOIN LATERAL generate_series(1, n)"
    )
    .insert()
    .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see("99 reports in locations shown")
        .assert_see("United Kingdom")
        .assert_see("Germany")
        .assert_dont_see("Action breakdown for Armenia")
        .assert_dont_see("Repeat blocks by account age")
        .assert_dont_see("Verification-only requests at home and abroad")
        .assert_dont_see("Action breakdown for Germany")
        .assert_dont_see("Action breakdown for United Kingdom")
        .assert_see("Canada")
        .assert_dont_see("Japan");
    Ok(())
}

#[laravel::test]
async fn findings_compare_reports_within_each_group_and_rank_suspensions(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT id FROM companies WHERE name = 'OpenAI (ChatGPT)'),
                'AM', CASE WHEN n <= 30 THEN 'AM' ELSE 'GE' END, '2026-02-01',
                CASE WHEN n % 2 = 0 THEN 3 ELSE 1 END,
                CASE WHEN n % 2 = 0 THEN 2 WHEN n % 3 = 0 THEN 3 ELSE 1 END,
                1 + (n-1)/20, 1, 1, false, false FROM generate_series(1,100) AS n"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT id FROM companies WHERE name = 'Google (Gemini)'), 'AM', 'AM',
                '2026-02-01', 1, CASE WHEN n = 10 THEN 2 ELSE 1 END, 1, 1, 1, false, false
         FROM generate_series(1,10) AS n"
    )
    .insert()
    .await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_dont_see("OpenAI (ChatGPT)")
        .assert_dont_see("Google (Gemini)")
        .assert_see("16 of 40 reports")
        .assert_see("35 of 70 reports")
        .assert_see("10 of 30 reports")
        .assert_see("10 of 20 reports");
    // Keep all five age groups and both residence groups present, but take one
    // outcome in each comparison below ten without changing its group size.
    db::query!("UPDATE reports SET action=1 WHERE id IN (SELECT id FROM reports WHERE residence=location AND action=2 ORDER BY id LIMIT 6)").update().await?;
    app.get("/findings")
        .await
        .assert_see("10 of 40 reports")
        .assert_see("Repeat blocks by account age");
    db::query!("UPDATE reports SET incident_count=1 WHERE id=(SELECT min(id) FROM reports WHERE account_age=2 AND incident_count>1)").update().await?;
    db::query!(
        "UPDATE reports SET action=1 WHERE id=(SELECT min(id) FROM reports WHERE residence=location AND action=2)"
    )
    .update()
    .await?;
    app.get("/findings")
        .await
        .assert_dont_see("Repeat blocks by account age")
        .assert_dont_see("Verification-only requests at home and abroad");
    Ok(())
}

#[laravel::test]
async fn travel_totals_cannot_isolate_one_countrys_verification_count(app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         SELECT gen_random_uuid(), (SELECT min(id) FROM companies), place,
                CASE WHEN n % 2 = 0 THEN place ELSE 'JP' END, '2026-02-01', 1, action, 1, 1, 1, false, false
         FROM (VALUES ('AM',1,10), ('AM',2,20), ('AM',3,10), ('GB',1,10), ('GB',2,1)) groups(place, action, size)
         CROSS JOIN LATERAL generate_series(1,size) n"
    )
    .insert()
    .await?;
    let before = app.get("/findings").await;
    before
        .assert_ok()
        .assert_see("51 reports in locations shown")
        .assert_see("10 of 25 reports")
        .assert_see("11 of 26 reports")
        .assert_dont_see("Action breakdown for Armenia")
        .assert_dont_see("Action breakdown for United Kingdom");
    db::query!("INSERT INTO reports (submission_key, company_id, location, residence, incident_month, incident_count,
         action, account_age, price, weekly_limit_count_4_weeks, card_used, vpn)
         VALUES(gen_random_uuid(), (SELECT min(id) FROM companies), 'AM', 'AM', '2026-02-01', 1, 2, 1, 1, 1, false, false)").insert().await?;
    app.get("/findings")
        .await
        .assert_ok()
        .assert_see("52 reports in locations shown");
    Ok(())
}
