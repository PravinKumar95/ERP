pub mod balance;
pub mod models;
pub mod parties;
pub mod purchases;

use axum::{
    routing::{get, put},
    Router,
};
use sqlx::PgPool;

pub fn routes() -> Router<PgPool> {
    Router::new()
        // Parties
        .route("/parties", get(parties::get_parties).post(parties::create_party))
        .route(
            "/parties/{id}",
            put(parties::update_party).delete(parties::delete_party),
        )
        // Purchases
        .route(
            "/purchases",
            get(purchases::get_purchases).post(purchases::create_purchase),
        )
        .route(
            "/purchases/{id}",
            put(purchases::update_purchase).delete(purchases::delete_purchase),
        )
}
