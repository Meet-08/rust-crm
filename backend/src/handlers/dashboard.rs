use axum::{Json, extract::State};
use sqlx::AssertSqlSafe;

use crate::{
    error::AppResult,
    models::{
        activities::{Activity, SELECT_ACTIVITIES},
        auth::AuthUser,
        dashboard::{Dashboard, MonthlySales, StageTotal, Stats},
    },
    state::AppState,
};

pub async fn summary(State(state): State<AppState>, _auth: AuthUser) -> AppResult<Json<Dashboard>> {
    let stats = sqlx::query_as::<_, Stats>(
        "SELECT
            (SELECT COUNT(*) FROM deals WHERE stage = 'Won') AS deals_won,
            (SELECT COUNT(*) FROM deals WHERE stage = 'Lost') AS deals_lost,
            (SELECT COUNT(*) FROM leads WHERE created_at >= date_trunc('month', NOW())) AS new_leads_this_month,
            (SELECT COUNT(*) FROM leads WHERE created_at >= date_trunc('month', NOW()) - INTERVAL '1 month' AND created_at < date_trunc('month', NOW())) AS new_leads_last_month,
            (SELECT COUNT(*) FROM deals WHERE stage NOT IN ('Won', 'Lost')) AS active_deals,
            (SELECT COALESCE(SUM(amount), 0)::DOUBLE PRECISION FROM deals WHERE stage NOT IN ('Won', 'Lost')) AS pipeline_value,
            (SELECT COALESCE(SUM(amount), 0)::DOUBLE PRECISION FROM deals WHERE stage = 'Won') AS won_revenue",
    )
    .fetch_one(&state.db)
    .await?;

    let monthly_sales = sqlx::query_as::<_, MonthlySales>(
        "SELECT
            to_char(m, 'Mon') AS month,
            COALESCE(SUM(d.amount), 0)::DOUBLE PRECISION AS revenue,
            COUNT(d.id) AS deals
        FROM generate_series(
            date_trunc('month', NOW()) - INTERVAL '5 months',
            date_trunc('month', NOW()),
            INTERVAL '1 month'
        ) AS m
        LEFT JOIN deals d
            ON d.stage = 'Won'
            AND date_trunc('month', COALESCE(d.expected_close::TIMESTAMPTZ, d.created_at)) = m
        GROUP BY m
        ORDER BY m",
    )
    .fetch_all(&state.db)
    .await?;

    let pipeline = sqlx::query_as::<_, StageTotal>(
        "SELECT
            stage,
            COUNT(*) AS count,
            COALESCE(SUM(amount), 0)::DOUBLE PRECISION AS value
        FROM deals
        WHERE stage NOT IN ('Won', 'Lost')
        GROUP BY stage
        ORDER BY CASE stage
            WHEN 'New' THEN 1
            WHEN 'Qualified' THEN 2
            WHEN 'Proposal' THEN 3
            WHEN 'Negotiation' THEN 4
            ELSE 5
        END",
    )
    .fetch_all(&state.db)
    .await?;

    let latest_activities = sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "{SELECT_ACTIVITIES}
        ORDER BY a.created_at DESC
        LIMIT 5"
    )))
    .fetch_all(&state.db)
    .await?;

    let upcoming_follow_ups = sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "{SELECT_ACTIVITIES}
        WHERE a.status = 'Pending' AND a.due_at IS NOT NULL
        ORDER BY a.due_at ASC
        LIMIT 5"
    )))
    .fetch_all(&state.db)
    .await?;

    Ok(Json(Dashboard {
        stats,
        monthly_sales,
        pipeline,
        latest_activities,
        upcoming_follow_ups,
    }))
}
