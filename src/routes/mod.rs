use axum::{Router, routing::{get, post}};

use crate::{
    handlers::gitea_webhook::receive_gitea_webhook,
    routes::health::health_check,
};

pub mod health;

pub fn router() -> Router<crate::state::AppState> {
    Router::new()
        .route("/healthz", get(health_check))
        .route("/webhook/gitea", post(receive_gitea_webhook))
}
