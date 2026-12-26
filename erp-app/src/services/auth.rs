use base64::Engine;
use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

pub const BACKEND_URL: &str = match option_env!("BACKEND_URL") {
    Some(url) => url,
    None => "http://127.0.0.1:9000/lambda-url/erp-backend",
};

fn backend_url() -> &'static str {
    BACKEND_URL.trim_end_matches('/')
}

#[cfg(target_family = "wasm")]
const SESSION_STORAGE_KEY: &str = "erp_auth_session";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoredSession {
    pub token: String,
    pub email: String,
    pub session_cookies: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignInResponse {
    pub token: String,
    pub email: String,
    pub session_cookies: Option<Vec<String>>,
}

#[derive(Serialize)]
struct SignInPayload<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct SignUpPayload<'a> {
    name: &'a str,
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct VerifyEmailPayload<'a> {
    email: &'a str,
    otp: &'a str,
}

#[derive(Serialize)]
struct RefreshPayload<'a> {
    session_cookies: &'a [String],
}

#[cfg(not(target_family = "wasm"))]
fn session_file_path() -> Option<std::path::PathBuf> {
    dirs::config_dir().map(|dir| dir.join("erp-app").join("session.json"))
}

#[cfg(not(target_family = "wasm"))]
pub fn load_session() -> Option<StoredSession> {
    let path = session_file_path()?;
    let contents = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&contents).ok()
}

#[cfg(not(target_family = "wasm"))]
pub fn save_session(session: &StoredSession) {
    let Some(path) = session_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(session) {
        let _ = std::fs::write(path, json);
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn clear_session() {
    if let Some(path) = session_file_path() {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(target_family = "wasm")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(target_family = "wasm")]
pub fn load_session() -> Option<StoredSession> {
    let storage = local_storage()?;
    let contents = storage.get_item(SESSION_STORAGE_KEY).ok().flatten()?;
    serde_json::from_str(&contents).ok()
}

#[cfg(target_family = "wasm")]
pub fn save_session(session: &StoredSession) {
    let Some(storage) = local_storage() else {
        return;
    };
    if let Ok(json) = serde_json::to_string(session) {
        let _ = storage.set_item(SESSION_STORAGE_KEY, &json);
    }
}

#[cfg(target_family = "wasm")]
pub fn clear_session() {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(SESSION_STORAGE_KEY);
    }
}

pub fn parse_jwt_exp(token: &str) -> Option<i64> {
    let mut parts = token.split('.');
    let _header = parts.next()?;
    let payload = parts.next()?;

    let decoded = URL_SAFE_NO_PAD
        .decode(payload.as_bytes())
        .or_else(|_| URL_SAFE.decode(payload.as_bytes()))
        .ok()?;
    let json: serde_json::Value = serde_json::from_slice(&decoded).ok()?;
    json.get("exp").and_then(|e| e.as_i64())
}

pub fn is_jwt_expired(token: &str) -> bool {
    if token.trim().is_empty() {
        return true;
    }
    if let Some(exp) = parse_jwt_exp(token) {
        let now = chrono::Utc::now().timestamp();
        now >= (exp - 10)
    } else {
        false
    }
}

pub fn extract_error_message(err_body: &str) -> String {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(err_body) {
        if let Some(m) = json.get("message").and_then(|m| m.as_str()) {
            return m.to_string();
        }
        if let Some(err_val) = json.get("error") {
            if let Some(e) = err_val.as_str() {
                return e.to_string();
            }
            if let Some(m) = err_val.get("message").and_then(|m| m.as_str()) {
                return m.to_string();
            }
        }
    }
    if err_body.trim().is_empty() {
        "An unexpected error occurred".to_string()
    } else {
        err_body.to_string()
    }
}

#[cfg(not(target_family = "wasm"))]
fn run_tokio<F, T>(future: F) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Failed to initialize HTTP runtime: {e}"))?;
    runtime.block_on(future)
}

pub async fn signin_async(email: String, password: String) -> Result<SignInResponse, String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/auth/signin", backend_url()))
        .json(&SignInPayload {
            email: &email,
            password: &password,
        })
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {e}"))?;

    if !status.is_success() {
        return Err(extract_error_message(&body));
    }

    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| "Invalid JSON returned from server.".to_string())?;

    let token = json
        .get("token")
        .and_then(|t| t.as_str())
        .or_else(|| {
            json.get("session")
                .and_then(|s| s.get("access_token"))
                .and_then(|t| t.as_str())
        })
        .ok_or_else(|| "Signed in, but no token returned.".to_string())?
        .to_string();

    let session_cookies = json.get("session_cookies").and_then(|c| {
        c.as_array().map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
    });

    Ok(SignInResponse {
        token,
        email,
        session_cookies,
    })
}

pub async fn signup_async(name: String, email: String, password: String) -> Result<(), String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/auth/signup", backend_url()))
        .json(&SignUpPayload {
            name: &name,
            email: &email,
            password: &password,
        })
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    if res.status().is_success() {
        Ok(())
    } else {
        let err_body = res.text().await.unwrap_or_default();
        Err(extract_error_message(&err_body))
    }
}

pub async fn verify_email_async(email: String, otp: String) -> Result<(), String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/auth/verify-email", backend_url()))
        .json(&VerifyEmailPayload {
            email: &email,
            otp: &otp,
        })
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    if res.status().is_success() {
        Ok(())
    } else {
        let err_body = res.text().await.unwrap_or_default();
        Err(extract_error_message(&err_body))
    }
}

pub async fn refresh_token_async(session_cookies: Vec<String>) -> Result<StoredSession, String> {
    if session_cookies.is_empty() {
        return Err("No session cookies".to_string());
    }

    let email = load_session().map(|s| s.email).unwrap_or_default();
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/auth/refresh", backend_url()))
        .json(&RefreshPayload {
            session_cookies: &session_cookies,
        })
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    if !res.status().is_success() {
        let err_body = res.text().await.unwrap_or_default();
        return Err(extract_error_message(&err_body));
    }

    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|_| "Invalid JSON returned from refresh.".to_string())?;

    let token = json
        .get("token")
        .and_then(|t| t.as_str())
        .ok_or_else(|| "Missing token in refresh response.".to_string())?
        .to_string();

    let new_cookies = json
        .get("session_cookies")
        .and_then(|c| {
            c.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
        })
        .or(Some(session_cookies));

    Ok(StoredSession {
        token,
        email,
        session_cookies: new_cookies,
    })
}

#[cfg(not(target_family = "wasm"))]
pub fn signin(email: String, password: String) -> Result<SignInResponse, String> {
    run_tokio(signin_async(email, password))
}

#[cfg(not(target_family = "wasm"))]
pub fn signup(name: String, email: String, password: String) -> Result<(), String> {
    run_tokio(signup_async(name, email, password))
}

#[cfg(not(target_family = "wasm"))]
pub fn verify_email(email: String, otp: String) -> Result<(), String> {
    run_tokio(verify_email_async(email, otp))
}

#[cfg(not(target_family = "wasm"))]
pub fn refresh_token(session_cookies: Vec<String>) -> Result<StoredSession, String> {
    run_tokio(refresh_token_async(session_cookies))
}
