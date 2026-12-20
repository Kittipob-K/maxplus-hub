use serde::Deserialize;

const BASE_URL: &str = "https://api.maxplus-ai.cc/v1";

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Invalid key: authentication failed")]
    Unauthorized,
    #[error("Server error ({0}): try again later")]
    ServerError(u16),
    #[error("Network error: cannot connect to api.maxplus-ai.cc")]
    NetworkError(String),
    #[error("Request timed out — check your connection")]
    Timeout,
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            ApiError::Timeout
        } else if e.is_connect() || e.is_request() || e.is_decode() {
            ApiError::NetworkError(e.to_string())
        } else {
            ApiError::NetworkError(e.to_string())
        }
    }
}

fn client(api_key: &str) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .connect_timeout(std::time::Duration::from_secs(10))
        .default_headers({
            let mut h = reqwest::header::HeaderMap::new();
            let auth = format!("Bearer {api_key}");
            let mut v = reqwest::header::HeaderValue::from_str(&auth).expect("bad key");
            v.set_sensitive(true);
            h.insert(reqwest::header::AUTHORIZATION, v);
            h
        })
        .build()
        .expect("client")
}

#[derive(Debug, Deserialize)]
pub struct Me {
    pub user: User,
    pub credit_usd: f64,
    #[serde(default)]
    pub daily_free_credit: Option<DailyFreeCredit>,
    pub key: KeyInfo,
}

#[derive(Debug, Deserialize)]
pub struct User {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
pub struct DailyFreeCredit {
    #[serde(default)]
    pub remaining_usd: Option<f64>,
    /// ISO 8601 timestamp when the daily free credit resets (e.g. "2024-01-15T00:00:00Z").
    #[serde(default)]
    pub reset_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct KeyInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub key_preview: String,
    #[serde(default)]
    pub limit_usd: Option<f64>,
    #[serde(default)]
    pub limit_used_usd: Option<f64>,
    #[serde(default)]
    pub limit_period: Option<String>,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub pool: String,
}

#[derive(Debug, Deserialize)]
pub struct ModelsResponse {
    pub data: Vec<Model>,
}

#[derive(Debug, Deserialize)]
pub struct Model {
    pub id: String,
    #[serde(default)]
    pub display_name: String,
}

pub async fn fetch_me(api_key: &str) -> Result<Me, ApiError> {
    let mut res = fetch_me_once(api_key).await;
    if matches!(
        res,
        Err(ApiError::Timeout) | Err(ApiError::ServerError(_))
    ) {
        res = fetch_me_once(api_key).await;
    }
    res
}

pub async fn fetch_models(api_key: &str) -> Result<ModelsResponse, ApiError> {
    let mut res = fetch_models_once(api_key).await;
    if matches!(
        res,
        Err(ApiError::Timeout) | Err(ApiError::ServerError(_))
    ) {
        res = fetch_models_once(api_key).await;
    }
    res
}

async fn fetch_me_once(api_key: &str) -> Result<Me, ApiError> {
    let resp = client(api_key)
        .get(format!("{BASE_URL}/me"))
        .send()
        .await
        .map_err(ApiError::from)?;
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    if status.is_server_error() {
        return Err(ApiError::ServerError(status.as_u16()));
    }
    if !status.is_success() {
        return Err(ApiError::NetworkError(format!("GET /me failed: {status}")));
    }
    resp.json::<Me>().await.map_err(ApiError::from)
}

async fn fetch_models_once(api_key: &str) -> Result<ModelsResponse, ApiError> {
    let resp = client(api_key)
        .get(format!("{BASE_URL}/models"))
        .send()
        .await
        .map_err(ApiError::from)?;
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    if status.is_server_error() {
        return Err(ApiError::ServerError(status.as_u16()));
    }
    if !status.is_success() {
        return Err(ApiError::NetworkError(format!(
            "GET /models failed: {status}"
        )));
    }
    resp.json::<ModelsResponse>().await.map_err(ApiError::from)
}
