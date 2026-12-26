use serde::{Deserialize, Serialize};

fn default_unit() -> String {
    "kg".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MaterialPurchase {
    pub id: String,
    pub date: String,
    pub material_name: String,
    pub party_name: String,
    pub party_id: Option<String>,
    pub quantity_kg: f64,
    #[serde(default = "default_unit")]
    pub unit: String,
    pub rate_per_kg: f64,
    pub total_amount: f64,
    pub advance_paid: f64,
    pub status: String,
    pub balance: f64,
    pub user_id: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Party {
    pub id: String,
    pub name: String,
    pub party_type: String,
    pub current_balance: f64,
    pub user_id: Option<String>,
    pub created_at: Option<String>,
}
