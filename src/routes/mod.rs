use crate::{AppError, AppResult, auth::Claims, models::{Transaction, WineQuantity}};
use axum::{
    Router,
    extract::{Json, State},
    routing::post,
    routing::get
};
use serde::Deserialize;
use sqlx::PgPool;

#[derive(Deserialize)]
pub struct ProduceWineRequest {
    pub name: String,
    pub variety_id: i32,
    pub vintage: i32,
    pub quantity: i32,
}

pub fn wine_routes() -> Router<PgPool> {
    Router::new()
    .route("/produce", post(produce_wine))
    .route("/inventory", get(get_inventory))
}

async fn get_inventory(
    State(pool): State<PgPool>,
    claims: Claims
) -> AppResult<Json<Vec<WineQuantity>>>{
    crate::auth::sync_actor(&pool, &claims).await?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Hard coded UUID for now since I forgot to run the creation before testing :)
    let wines = sqlx::query_as!(
        WineQuantity,
        r#"
            SELECT v.name variety, w.name name, w.vintage vintage, p.display_name producer, total quantity FROM inventory_view inv 
            INNER JOIN wine w on inv.wine_id = w.id
            INNER JOIN variety v on w.variety_id = v.id
            INNER JOIN actor p on w.producer = p.id
            WHERE actor_id = $1;
        "#,
        claims.sub
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit()
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(wines))
}

async fn produce_wine(
    State(pool): State<PgPool>,
    claims: Claims,
    Json(payload): Json<ProduceWineRequest>,
) -> AppResult<Json<Transaction>> {

    crate::auth::sync_actor(&pool, &claims).await?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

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
