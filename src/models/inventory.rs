use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Type)]
#[sqlx(type_name = "wine_color", rename_all = "lowercase")]
pub enum WineColor {
    Red,
    White,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Variety {
    pub id: i32,
    pub name: String,
    pub color: WineColor,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Wine {
    pub id: i32,
    pub producer: Uuid,
    pub variety: i32,
    pub name: String,
    pub vintage: i32,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WineQuantity {
    pub variety: String,
    pub name: String,
    pub vintage: i32,
    pub producer: String,
    pub quantity: Option<i64>
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub actor_from: Option<Uuid>,
    pub actor_to: Option<Uuid>,
    pub wine_id: i32,
    pub quantity: i32,
    pub transferred_at: Option<chrono::DateTime<chrono::Utc>>,
}
