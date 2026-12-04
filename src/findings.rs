use laravel::{db, prelude::*};
use serde::Serialize;

const MIN_REPORTS: i64 = 10;

#[derive(db::FromRow, Serialize)]
struct Company {
    name: String,
    reports: i64,
}

#[derive(db::FromRow, Serialize)]
struct ComparisonRow {
    comparison: String,
    group_code: i16,
    matches: i64,
    reports: i64,
    percentage: i64,
}

#[derive(db::FromRow, Serialize)]
struct Location {
    name: String,
    reports: i64,
    suspension: Option<i64>,
    verification: Option<i64>,
    both: Option<i64>,
}

#[derive(db::FromRow, Serialize)]
struct AppealRow {
    reason_group: i16,
    appealed: i64,
    declined: i64,
    unavailable: i64,
    reports: i64,
}

pub async fn index() -> laravel::Result<laravel::view::View> {
    let mut companies = company_counts().await?;
    let mut locations = location_counts().await?;
    let verification: i64 = locations.iter().filter_map(|l| l.verification).sum();
    let rare_verification = (1..MIN_REPORTS).contains(&verification);
    let appeals = if rare_verification {
        Vec::new()
    } else {
        appeal_counts().await?
    };
    suppress_ranking(&mut companies, |c| c.reports, rare_verification);
    protect_locations(&mut locations);
    let total: i64 = locations.iter().map(|location| location.reports).sum();
    let rows = comparisons().await?;
    let (travel, age): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.comparison == "location");
    Ok(view(
        "findings",
        data! { companies, locations, total, travel, age, appeals, minimum => MIN_REPORTS },
    ))
}

// Treat the cohort and suspension totals as public: other charts can reproduce them.
// If the hidden remainder is small, withhold the smallest eligible row as well.
fn suppress_ranking<T>(rows: &mut Vec<T>, count: impl Fn(&T) -> i64, protect_complement: bool) {
    let hidden: i64 = rows.iter().map(&count).filter(|n| *n < MIN_REPORTS).sum();
    rows.retain(|row| count(row) >= MIN_REPORTS);
    if (1..MIN_REPORTS).contains(&hidden) || (protect_complement && hidden < MIN_REPORTS) {
        rows.pop();
    }
}

fn protect_locations(locations: &mut Vec<Location>) {
    let complete = |l: &Location| {
        [l.suspension, l.verification, l.both]
            .iter()
            .all(|n| *n >= Some(MIN_REPORTS))
    };
    let incomplete = locations.iter().any(|l| !complete(l));
    suppress_ranking(locations, |l| l.reports, false);
    // Leave one full-sized breakdown in the undisclosed pool so that subtracting
    // every published action row from its all-time total cannot isolate a small cell.
    let buffer = incomplete.then(|| locations.iter().rposition(&complete)).flatten();
    for (i, location) in locations.iter_mut().enumerate() {
        if !complete(location) || Some(i) == buffer {
            location.suspension = None;
            location.verification = None;
            location.both = None;
        }
    }
}

async fn appeal_counts() -> laravel::Result<Vec<AppealRow>> {
    db::query!(
        "WITH groups AS (
            SELECT CASE WHEN reason BETWEEN 1 AND 6 THEN 1 ELSE reason END::smallint AS reason_group,
                   count(*) FILTER (WHERE appeal = 1) AS appealed,
                   count(*) FILTER (WHERE appeal = 2) AS declined,
                   count(*) FILTER (WHERE appeal = 3) AS unavailable, count(*) AS reports
            FROM reports WHERE action IN (1, 3) AND reason BETWEEN 1 AND 8 AND appeal BETWEEN 1 AND 3

            GROUP BY 1
        )
        SELECT * FROM groups WHERE (SELECT count(*) = 3 AND min(least(appealed, declined, unavailable)) >= {MIN_REPORTS}
                                    FROM groups) ORDER BY reason_group"
    )
    .select_as::<AppealRow>()
    .await
}

async fn company_counts() -> laravel::Result<Vec<Company>> {
    db::query!(
        "SELECT CASE WHEN c.verified_at IS NULL THEN 'Another company' ELSE c.name END AS name, count(*) AS reports
         FROM reports JOIN companies c ON c.id = reports.company_id WHERE action IN (1, 3)

         GROUP BY 1
         ORDER BY count(*) DESC, 1"
    )
    .select_as::<Company>()
    .await
}

async fn location_counts() -> laravel::Result<Vec<Location>> {
    db::query!(
        "SELECT c.name, count(*) AS reports,
                   count(*) FILTER (WHERE action = 1) AS suspension,
                   count(*) FILTER (WHERE action = 2) AS verification,
                   count(*) FILTER (WHERE action = 3) AS \"both\"
            FROM reports JOIN countries c ON c.code = reports.location

            GROUP BY c.code, c.name ORDER BY reports DESC, c.name"
    )
    .select_as::<Location>()
    .await
}

async fn comparisons() -> laravel::Result<Vec<ComparisonRow>> {
    db::query!(
        "WITH counts AS (
            SELECT comparison, group_code, count(*) FILTER (WHERE outcome) AS matches, count(*) AS reports
            FROM reports
            CROSS JOIN LATERAL (VALUES
                ('location', CASE WHEN residence = location THEN 0 ELSE 1 END::smallint, action = 2),
                ('age', account_age, incident_count > 1)
            ) AS groups(comparison, group_code, outcome)

            GROUP BY comparison, group_code
        ), publishable AS (
            SELECT comparison FROM counts GROUP BY comparison
            HAVING min(least(matches, reports - matches)) >= {MIN_REPORTS}
               AND count(*) = CASE comparison WHEN 'location' THEN 2 ELSE 5 END
        )
        SELECT comparison, group_code, matches, reports, round(100.0 * matches / reports)::bigint AS percentage
        FROM counts JOIN publishable USING (comparison) ORDER BY group_code"
    )
    .select_as::<ComparisonRow>()
    .await
}
