use axum::Router;
use sqlx::PgPool;

/// Domain API routes will be mounted here as modules are added.
/// Initial deployment trigger.
pub fn routes() -> Router<PgPool> {
    Router::new()
}
