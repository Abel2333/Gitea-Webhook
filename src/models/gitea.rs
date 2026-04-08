use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiteaWebhookEnvelope {
    pub event: String,
    pub delivery: Option<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiteaPushEvent {
    #[serde(rename = "ref")]
    pub r#ref: String,
    pub before: String,
    pub after: String,
    pub repository: GiteaRepository,
    pub pusher: GiteaUser,
    pub sender: GiteaUser,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiteaRepository {
    pub id: i64,
    pub name: String,
    pub full_name: String,
    pub html_url: String,
    pub clone_url: Option<String>,
    pub default_branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiteaUser {
    pub id: i64,
    pub login: String,
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub username: Option<String>,
}
