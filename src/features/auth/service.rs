use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
pub struct Response {
    pub success: bool,
    pub message: String,
    pub code: u16,
}

pub async fn login(
    username: &str,
    password: &str,
) -> Result<Response, Box<dyn std::error::Error + Send + Sync>> {
    let api_url = "http://10.0.2.2:8081";

    let url = format!("{}/login", api_url.trim_end_matches('/'));

    let res = reqwest::Client::new()
        .post(&url)
        .json(&LoginRequest {
            username: username.to_string(),
            password: password.to_string(),
        })
        .send()
        .await?;

    let result = res.json::<Response>().await?;

    Ok(result)
}
