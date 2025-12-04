use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Application error type for HTTP responses
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("RPC error: {0}")]
    Rpc(#[from] zev_core::ZevError),

    #[error("Transaction parsing error: {0}")]
    TransactionParse(String),

    #[error("Address generation error: {0}")]
    AddressGeneration(String),

    #[error("Address not found: {0}")]
    AddressNotFound(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Rpc(ref err) => (
                StatusCode::BAD_GATEWAY,
                format!("Zcash node error: {}", err),
            ),
            AppError::TransactionParse(ref msg) => (
                StatusCode::BAD_REQUEST,
                format!("Transaction parsing failed: {}", msg),
            ),
            AppError::AddressGeneration(ref msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Address generation failed: {}", msg),
            ),
            AppError::AddressNotFound(ref id) => (
                StatusCode::NOT_FOUND,
                format!("Address not found: {}", id),
            ),
            AppError::InvalidInput(ref msg) => (
                StatusCode::BAD_REQUEST,
                format!("Invalid input: {}", msg),
            ),
            AppError::Internal(ref msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Internal error: {}", msg),
            ),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}

/// Convenience type alias for Results
pub type ApiResult<T> = Result<T, AppError>;
