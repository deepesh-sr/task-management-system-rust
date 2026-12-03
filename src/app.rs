use axum::{Router, routing::get};

use crate::routes::health::health;

pub fn build_route()-> Router{
    Router::new()
    .route("/", get(|| async { "Hello, World!" }))
    .route("/health", get(health))
}