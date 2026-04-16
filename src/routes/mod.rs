use crate::{AppError, AppResult, auth::Claims, models::Transaction};
use axum::{
    Router,
    extract::{Json, State},
    routing::post,
};
use serde::Deserialize;
use sqlx::PgPool;

// Define the input for our production endpoint
#[derive(Deserialize)]
pub struct ProduceWineRequest {
    pub name: String,
    pub variety_id: i32,
    pub vintage: i32,
    pub quantity: i32,
}

pub fn wine_routes() -> Router<PgPool> {
    Router::new().route("/produce", post(produce_wine))
}

async fn produce_wine(
    State(pool): State<PgPool>,
    claims: Claims, // Extracted from JWT
    Json(payload): Json<ProduceWineRequest>,
) -> AppResult<Json<Transaction>> {
    // 1. Ensure the user exists in the actor table
    crate::auth::sync_actor(&pool, &claims).await?;

    // 2. Run everything in a DB Transaction for safety
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // 3. Insert or get the wine record
    // Note: We assume the user (claims.sub) is a winery for this request
    let wine_id = sqlx::query!(
        r#"
        INSERT INTO wine (producer, variety_id, name, vintage)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (name, producer, vintage) DO UPDATE SET name = EXCLUDED.name
        RETURNING id
        "#,
        claims.sub,
        payload.variety_id,
        payload.name,
        payload.vintage
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .id;

    let transaction = sqlx::query_as!(
        Transaction,
        r#"
        INSERT INTO transaction (actor_to, wine_id, quantity)
        VALUES ($1, $2, $3)
        RETURNING id, actor_from, actor_to, wine_id, quantity, transferred_at
        "#,
        claims.sub,
        wine_id,
        payload.quantity
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(transaction))
}
