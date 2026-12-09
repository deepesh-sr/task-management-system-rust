use axum::{extract::{Request, State}, http::{StatusCode, request}, middleware::Next, response::Response};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

#[derive(Serialize,Deserialize)]
struct JWTClaims{
    sub : String, 
    iat : usize,
    exp : usize
}

pub async fn auth_jwt(
    State(state) : State<AppState>,
    mut request : Request, 
    next : Next
)-> Result<Response , StatusCode>{

    let header = request
        .headers()
        .get("AUTHORIZATION")
        .and_then(|value| value
            .to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?; 

    let ( scheme , token) = header.split_once(' ').ok_or(StatusCode::UNAUTHORIZED)?; 

    if !scheme.eq_ignore_ascii_case("Bearer") || token.trim().is_empty(){
        return Err(StatusCode::UNAUTHORIZED);
    }

    let key = DecodingKey::from_secret(state.jwtsecret.as_bytes()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?; 

    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_required_spec_claims(&["exp", "sub"]);

    let claims  = decode::<JWTClaims>(&token, &key, &validation).map_err(|_|StatusCode::UNAUTHORIZED)?.claims; 

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_|StatusCode::UNAUTHORIZED)?; 

    request.extensions_mut().insert(user_id); 

    Ok(next.run(request).await)

}