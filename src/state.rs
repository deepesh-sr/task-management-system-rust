use std::sync::Arc;

use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState{
    pub pool : PgPool,
    pub jwtsecret : Arc<str>,
    pub developement : bool 
}