use axum::{Router, middleware, routing::{get, post}};

use crate::{repositories::{login::{self, login, verify_login}, middleware::auth_jwt, user::{create_user, get_users}}, routes::{auth::me, health::health}, state::AppState};


pub fn build_route(state : AppState)-> Router{

    let protected_routes = Router::new()
    .route("/auth/me", get(me))
    .route_layer(middleware::from_fn_with_state(state.clone(), auth_jwt));

    Router::new()
    .route("/", get(|| async { "Hello, World!" }))
    .route("/health", get(health))
    .route("/users", post(create_user))
    .route("/getuser", get(get_users))
    .route("/auth/login", post(login))
    .route("/auth/verify", post(verify_login))
    .merge(protected_routes)
    .with_state(state)
}


