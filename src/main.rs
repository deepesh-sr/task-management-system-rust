mod app;
mod routes;
mod domain;
pub mod dto;

use axum::{Router, routing::get};
use tracing_subscriber::EnvFilter;

use crate::app::build_route;

#[tokio::main]
async fn main()->Result<(), Box<dyn std::error::Error>>{

    tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::try_from_default_env()
        .unwrap_or_else(|_|{EnvFilter::new("info")})).init();
    
    let app = build_route();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    
    let address = listener.local_addr()?; 

    tracing::info!(%address,"Server listening"); 

    axum::serve(listener, app).await?;
        
    Ok(())
}


