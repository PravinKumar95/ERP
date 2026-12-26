use axum::{
    extract::{FromRef, FromRequestParts, State},
    http::{request::Parts, StatusCode},
    routing::{get, post},
    Router,
};
use dotenv::dotenv;
use lambda_http::{run, tracing, Error};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::{env, time::Duration};
use tower_http::cors::{Any, CorsLayer};

mod api;
mod auth;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    dotenv().ok();

    if env::var("NEON_AUTH_JWKS_URL").is_ok() {
        auth::init_jwks().await;
    } else {
        tracing::warn!("NEON_AUTH_JWKS_URL not set; skipping JWKS initialization");
    }

    let db_connection_str = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost".to_string());

    // Set up connection pool (lazy: won't block startup if Neon DB is suspended)
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(30))
        .connect_lazy(&db_connection_str)
        .expect("invalid database URL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(health_check))
        .route("/protected", get(protected_handler))
        .route("/api/auth/signup", post(auth::signup))
        .route("/api/auth/signin", post(auth::signin))
        .route("/api/auth/refresh", post(auth::refresh_token))
        .route("/api/auth/verify-email", post(auth::verify_email))
        .nest("/api", api::routes())
        .layer(cors)
        .with_state(pool);

    run(app).await
}

async fn protected_handler(user: auth::AuthenticatedUser) -> Result<String, (StatusCode, String)> {
    Ok(format!("Hello, user {}! You are authenticated.", user.user_id))
}

async fn health_check(State(pool): State<PgPool>) -> Result<String, (StatusCode, String)> {
    sqlx::query_scalar("select 'erp-backend ok'")
        .fetch_one(&pool)
        .await
        .map_err(internal_error)
}

#[allow(dead_code)]
struct DatabaseConnection(sqlx::pool::PoolConnection<sqlx::Postgres>);

impl<S> FromRequestParts<S> for DatabaseConnection
where
    PgPool: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(_parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let pool = PgPool::from_ref(state);
        let conn = pool.acquire().await.map_err(internal_error)?;
        Ok(Self(conn))
    }
}

fn internal_error<E>(err: E) -> (StatusCode, String)
where
    E: std::error::Error,
{
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}
