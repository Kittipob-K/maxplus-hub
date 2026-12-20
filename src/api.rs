use serde::Deserialize;

const BASE_URL: &str = "https://api.maxplus-ai.cc/v1";

fn client(api_key: &str) -> reqwest::Client {
    reqwest::Client::builder()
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

pub async fn fetch_me(api_key: &str) -> anyhow::Result<Me> {
    let resp = client(api_key)
        .get(format!("{BASE_URL}/me"))
        .send()
        .await?;
    if !resp.status().is_success() {
        anyhow::bail!("GET /me failed: {}", resp.status());
    }
    Ok(resp.json::<Me>().await?)
}

pub async fn fetch_models(api_key: &str) -> anyhow::Result<ModelsResponse> {
    let resp = client(api_key)
        .get(format!("{BASE_URL}/models"))
        .send()
        .await?;
    if !resp.status().is_success() {
        anyhow::bail!("GET /models failed: {}", resp.status());
    }
    Ok(resp.json::<ModelsResponse>().await?)
}
