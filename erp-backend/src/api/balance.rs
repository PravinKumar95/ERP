use sqlx::PgPool;
use uuid::Uuid;

/// Recalculates and updates a supplier party's balance from material_purchases.
/// Negative balance means the business owes the supplier; positive means advance surplus.
pub async fn sync_party_balance(
    pool: &PgPool,
    party_name: &str,
    party_id: Option<Uuid>,
    user_id: &str,
) {
    let party_opt: Option<(Uuid, String)> = if let Some(pid) = party_id {
        sqlx::query_as("SELECT id, name FROM parties WHERE id = $1 AND user_id = $2")
            .bind(pid)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .unwrap_or(None)
    } else {
        sqlx::query_as("SELECT id, name FROM parties WHERE name = $1 AND user_id = $2")
            .bind(party_name)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .unwrap_or(None)
    };

    let (target_id, target_name) = match party_opt {
        Some((id, name)) => (Some(id), name),
        None => (party_id, party_name.to_string()),
    };

    let total_balance: Option<f64> = if let Some(pid) = target_id {
        sqlx::query_scalar(
            "SELECT SUM(advance_paid - total_amount) FROM material_purchases \
             WHERE (party_id = $1 OR (party_id IS NULL AND party_name = $2)) AND user_id = $3",
        )
        .bind(pid)
        .bind(&target_name)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap_or(None)
    } else {
        sqlx::query_scalar(
            "SELECT SUM(advance_paid - total_amount) FROM material_purchases \
             WHERE party_name = $1 AND user_id = $2",
        )
        .bind(&target_name)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap_or(None)
    };

    let balance = total_balance.unwrap_or(0.0);

    if let Some(pid) = target_id {
        let _ = sqlx::query("UPDATE parties SET current_balance = $1 WHERE id = $2 AND user_id = $3")
            .bind(balance)
            .bind(pid)
            .bind(user_id)
            .execute(pool)
            .await;
    } else {
        let _ = sqlx::query(
            "UPDATE parties SET current_balance = $1 WHERE name = $2 AND user_id = $3",
        )
        .bind(balance)
        .bind(&target_name)
        .bind(user_id)
        .execute(pool)
        .await;
    }
}
