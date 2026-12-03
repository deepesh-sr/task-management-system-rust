mod app;
mod routes;
mod domain;
pub mod state;
pub mod dto;

use axum::{Router, routing::get};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use crate::{app::build_route, state::AppState};

#[tokio::main]
async fn main()->Result<(), Box<dyn std::error::Error>>{

    dotenvy::dotenv().ok(); 

    tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::try_from_default_env()
        .unwrap_or_else(|_|{EnvFilter::new("info")})).init();
    
    let database_url = std::env::var("DATABASE_URL")?; 

    let pool = PgPoolOptions::new().max_connections(5).connect(&database_url).await?; 

    let app = build_route(AppState{pool});

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    
    let address = listener.local_addr()?; 

    tracing::info!(%address,"Server listening"); 

    axum::serve(listener, app).await?;
        
    Ok(())
}


