use axum::{
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap, StatusCode},
    Json,
};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
}

#[derive(Debug, Deserialize)]
struct Jwk {
    pub kid: String,
    #[allow(dead_code)]
    pub kty: String,
    #[allow(dead_code)]
    pub alg: Option<String>,
    #[allow(dead_code)]
    pub crv: Option<String>,
    pub x: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

static JWKS: OnceCell<Jwks> = OnceCell::new();

pub async fn init_jwks() {
    let jwks_url = env::var("NEON_AUTH_JWKS_URL").expect("NEON_AUTH_JWKS_URL must be set");
    let client = reqwest::Client::new();

    let mut retries = 5;
    let mut last_error = String::new();

    while retries > 0 {
        match client.get(&jwks_url).send().await {
            Ok(res) => {
                if res.status().is_success() {
                    let jwks: Jwks = res.json().await.expect("Failed to parse JWKS");
                    JWKS.set(jwks).expect("JWKS already initialized");
                    return;
                } else {
                    last_error = format!(
                        "Status {}: {}",
                        res.status(),
                        res.text().await.unwrap_or_default()
                    );
                }
            }
            Err(e) => {
                last_error = e.to_string();
            }
        }

        retries -= 1;
        if retries > 0 {
            lambda_http::tracing::warn!(
                "JWKS fetch failed, retrying in 2 seconds... Error: {}",
                last_error
            );
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    }

    panic!(
        "Failed to fetch JWKS after retries. Last error: {}",
        last_error
    );
}

pub struct AuthenticatedUser {
    pub user_id: String,
}

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header".to_string(),
            ))?;

        if !auth_header.starts_with("Bearer ") {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Invalid Authorization header format".to_string(),
            ));
        }

        let token = &auth_header["Bearer ".len()..];
        let header = decode_header(token)
            .map_err(|e| (StatusCode::UNAUTHORIZED, format!("decode_header failed: {e}")))?;
        let kid = header.kid.ok_or((
            StatusCode::UNAUTHORIZED,
            "Missing kid in token header".to_string(),
        ))?;

        let jwks = JWKS.get().ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "JWKS not initialized".to_string(),
        ))?;

        let jwk = jwks
            .keys
            .iter()
            .find(|k| k.kid == kid)
            .ok_or((StatusCode::UNAUTHORIZED, "Invalid kid".to_string()))?;

        let x = jwk.x.as_deref().ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "Missing 'x' in JWK".to_string(),
        ))?;

        let decoding_key = DecodingKey::from_ed_components(x)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let mut validation = Validation::new(Algorithm::EdDSA);
        validation.validate_aud = false;

        let decoded = decode::<Claims>(token, &decoding_key, &validation)
            .map_err(|e| (StatusCode::UNAUTHORIZED, format!("decode failed: {e}")))?;

        Ok(AuthenticatedUser {
            user_id: decoded.claims.sub,
        })
    }
}

fn get_neon_auth_origin(neon_auth_url: &str) -> String {
    if let Ok(url) = reqwest::Url::parse(neon_auth_url) {
        url.origin().ascii_serialization()
    } else {
        "http://localhost:8080".to_string()
    }
}

pub async fn signin(
    _headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let neon_auth_url = env::var("NEON_AUTH_URL").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "NEON_AUTH_URL missing".to_string(),
        )
    })?;

    let origin = get_neon_auth_origin(&neon_auth_url);
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{neon_auth_url}/sign-in/email"))
        .header("Origin", &origin)
        .header("Referer", &origin)
        .json(&payload)
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let status = res.status();
    let cookies = res
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect::<Vec<_>>();

    let json = res
        .json::<serde_json::Value>()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !status.is_success() {
        return Err((
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_REQUEST),
            json.to_string(),
        ));
    }

    if !cookies.is_empty() {
        let mut jwt_req = client.get(format!("{neon_auth_url}/token"));
        for cookie in &cookies {
            jwt_req = jwt_req.header(reqwest::header::COOKIE, cookie);
        }

        let jwt_res = jwt_req
            .send()
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("JWT request error: {e}")))?;
        let jwt_status = jwt_res.status();
        if !jwt_status.is_success() {
            let text = jwt_res.text().await.unwrap_or_default();
            return Err((
                StatusCode::from_u16(jwt_status.as_u16())
                    .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                format!("Failed to fetch JWT: {text}"),
            ));
        }

        if let Ok(jwt_json) = jwt_res.json::<serde_json::Value>().await
            && let Some(jwt_token) = jwt_json.get("token")
        {
            let mut final_json = json.clone();
            if let Some(obj) = final_json.as_object_mut() {
                obj.insert("token".to_string(), jwt_token.clone());
                obj.insert("session_cookies".to_string(), serde_json::json!(cookies));
            }
            return Ok(Json(final_json));
        }
    }

    Ok(Json(json))
}

pub async fn signup(
    _headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let neon_auth_url = env::var("NEON_AUTH_URL").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "NEON_AUTH_URL missing".to_string(),
        )
    })?;

    let origin = get_neon_auth_origin(&neon_auth_url);
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{neon_auth_url}/sign-up/email"))
        .header("Origin", &origin)
        .header("Referer", &origin)
        .json(&payload)
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to parse Neon Auth response: {e} — raw: {body}"),
        )
    })?;

    if !status.is_success() {
        return Err((
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_REQUEST),
            json.to_string(),
        ));
    }

    Ok(Json(json))
}

pub async fn verify_email(
    _headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let neon_auth_url = env::var("NEON_AUTH_URL").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "NEON_AUTH_URL missing".to_string(),
        )
    })?;

    let origin = get_neon_auth_origin(&neon_auth_url);
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{neon_auth_url}/email-otp/verify-email"))
        .header("Origin", &origin)
        .header("Referer", &origin)
        .json(&payload)
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let status = res.status();
    let body = res
        .text()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to parse verify response: {e} — raw: {body}"),
        )
    })?;

    if !status.is_success() {
        return Err((
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_REQUEST),
            json.to_string(),
        ));
    }

    Ok(Json(json))
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub session_cookies: Vec<String>,
}

pub async fn refresh_token(
    Json(payload): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let neon_auth_url = env::var("NEON_AUTH_URL").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "NEON_AUTH_URL missing".to_string(),
        )
    })?;

    if payload.session_cookies.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "No session cookies provided".to_string(),
        ));
    }

    let client = reqwest::Client::new();
    let mut jwt_req = client.get(format!("{neon_auth_url}/token"));
    for cookie in &payload.session_cookies {
        jwt_req = jwt_req.header(reqwest::header::COOKIE, cookie);
    }

    let jwt_res = jwt_req
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("JWT request error: {e}")))?;

    let status = jwt_res.status();
    let new_cookies = jwt_res
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect::<Vec<_>>();

    if !status.is_success() {
        let text = jwt_res.text().await.unwrap_or_default();
        return Err((
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            format!("Failed to fetch JWT: {text}"),
        ));
    }

    let jwt_json = jwt_res.json::<serde_json::Value>().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to parse JWT response: {e}"),
        )
    })?;

    let jwt_token = jwt_json.get("token").ok_or((
        StatusCode::INTERNAL_SERVER_ERROR,
        "No token field in JWT response".to_string(),
    ))?;

    let cookies_to_return = if !new_cookies.is_empty() {
        new_cookies
    } else {
        payload.session_cookies
    };

    Ok(Json(serde_json::json!({
        "token": jwt_token,
        "session_cookies": cookies_to_return,
    })))
}
