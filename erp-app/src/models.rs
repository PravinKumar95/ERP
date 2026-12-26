use serde::{Deserialize, Serialize};

/// Active authenticated user session held in app state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserSession {
    pub email: String,
    pub token: String,
    pub session_cookies: Option<Vec<String>>,
}

/// Summary card metric displayed on the Dashboard screen.
#[derive(Debug, Clone, PartialEq)]
pub struct MetricCardData {
    pub title: &'static str,
    pub value: &'static str,
    pub subtitle: &'static str,
}
