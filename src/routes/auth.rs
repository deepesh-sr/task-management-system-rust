use axum::{Extension, Json, http::StatusCode};
use serde::Serialize;
use uuid::Uuid;


#[derive(Serialize)]
pub struct MeResponse{
    pub user_id : Uuid
}


pub async fn me(Extension(user_id) : Extension<Uuid>)-> Json<MeResponse>{
    Json(MeResponse{
        user_id
    })
}