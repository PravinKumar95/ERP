use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

fn default_unit() -> String {
    "kg".to_string()
}

pub fn normalize_unit(unit: &str) -> String {
    if unit.eq_ignore_ascii_case("pcs") || unit.eq_ignore_ascii_case("piece") {
        "pcs".to_string()
    } else {
        "kg".to_string()
    }
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct Party {
    pub id: Uuid,
    pub name: String,
    pub party_type: String,
    pub current_balance: f64,
    pub user_id: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Clone)]
pub struct CreateParty {
    pub name: String,
    pub party_type: String,
    #[serde(default)]
    pub current_balance: f64,
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct MaterialPurchase {
    pub id: Uuid,
    pub date: String,
    pub material_name: String,
    pub party_name: String,
    pub party_id: Option<Uuid>,
    pub quantity_kg: f64,
    #[serde(default = "default_unit")]
    pub unit: String,
    pub rate_per_kg: f64,
    pub total_amount: f64,
    pub advance_paid: f64,
    pub status: String,
    pub balance: f64,
    pub user_id: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, Clone)]
pub struct CreateMaterialPurchase {
    pub date: String,
    pub material_name: String,
    pub party_name: String,
    pub party_id: Option<Uuid>,
    pub quantity_kg: f64,
    #[serde(default = "default_unit")]
    pub unit: String,
    pub rate_per_kg: f64,
    pub total_amount: f64,
    pub advance_paid: f64,
    pub status: String,
    pub balance: f64,
}
