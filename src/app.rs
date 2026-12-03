use axum::{Router, routing::get};

use crate::{routes::health::health, state::AppState};

pub fn build_route(state : AppState)-> Router{
    Router::new()
    .route("/", get(|| async { "Hello, World!" }))
    .route("/health", get(health))
    .with_state(state)
}