use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::fmt;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug)]
pub enum AppError {
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Internal(msg) => write!(f, "Internal Error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::Internal(msg) => {
                // ADD THIS LINE
                eprintln!("SERVER ERROR: {}", msg);
                (axum::http::StatusCode::INTERNAL_SERVER_ERROR, msg)
            } // ... other variants
        };

        (status, message).into_response()
    }
}
