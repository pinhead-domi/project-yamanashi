pub mod claims; // We'll create this next

pub use claims::Claims;

use crate::{AppError, AppResult};
use sqlx::PgPool;

pub async fn sync_actor(pool: &PgPool, claims: &Claims) -> AppResult<()> {
    let name = claims
        .preferred_username
        .as_deref()
        .unwrap_or("Unknown User");

    sqlx::query!(
        r#"
        INSERT INTO actor (id, display_name)
        VALUES ($1, $2)
        ON CONFLICT (id) DO NOTHING
        "#,
        claims.sub,
        name
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        r#"
        INSERT INTO winery (id)
        VALUES ($1)
        ON CONFLICT (id) DO NOTHING
        "#,
        claims.sub
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(())
}
