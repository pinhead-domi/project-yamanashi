use crate::AppResult;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub async fn init_pool(url: &str) -> AppResult<PgPool> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(url)
        .await
        .map_err(|e| crate::AppError::Internal(e.to_string()))
}
