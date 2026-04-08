use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::HeaderMap,
};
use serde::Serialize;
use serde_json::Value;
use tracing::info;

use crate::{
    error::AppError,
    models::gitea::{GiteaPushEvent, GiteaWebhookEnvelope},
    state::AppState,
    utils::headers::{header_value, optional_header_value},
};

const X_GITEA_EVENT: &str = "x-gitea-event";
const X_GITEA_DELIVERY: &str = "x-gitea-delivery";

#[derive(Debug, Serialize)]
pub struct WebhookAcceptedResponse {
    pub event: String,
    pub delivery: Option<String>,
    pub parsed_as: &'static str,
}

pub async fn receive_gitea_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<WebhookAcceptedResponse>, AppError> {
    let event = header_value(&headers, X_GITEA_EVENT)?;
    let delivery = optional_header_value(&headers, X_GITEA_DELIVERY)?;
    let payload: Value = serde_json::from_slice(&body)?;
    let envelope = GiteaWebhookEnvelope {
        event: event.clone(),
        delivery: delivery.clone(),
        payload: payload.clone(),
    };

    let parsed_as = match event.as_str() {
        "push" => {
            let push_event: GiteaPushEvent = serde_json::from_value(payload)?;
            info!(
                target_url = %state.config.target.url,
                event = %event,
                delivery = delivery.as_deref().unwrap_or(""),
                repository = %push_event.repository.full_name,
                r#ref = %push_event.r#ref,
                "accepted gitea push webhook"
            );
            "gitea.push"
        }
        _ => {
            info!(
                target_url = %state.config.target.url,
                event = %event,
                delivery = delivery.as_deref().unwrap_or(""),
                "accepted unsupported gitea webhook as raw envelope"
            );
            "gitea.raw"
        }
    };

    let _ = envelope;

    Ok(Json(WebhookAcceptedResponse {
        event,
        delivery,
        parsed_as,
    }))
}
