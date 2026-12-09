use axum::{Json, extract::State, http::StatusCode};
use chrono::{Date, DateTime, Duration, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use tokio::io::Join;
use tracing_subscriber::registry::Data;
use uuid::Uuid;

use crate::{dto::{ChallengeRequest, ChallengeResponse, LoginChallengeResponse, LoginRequest}, password::{self, verify_password}, repositories::{auth::{consume_challange_at, create_challenge_id, create_login_code, get_challenge_for_login, store_failed_attempt}, user::get_user_by_email_for_login}, state::AppState};

const MAX_ATTEMPTS : i32 = 5; 
const TIME_TO_LIVE_IN_SECONDS : u64= 600;  
const JWT_EXPIRATION_TIME : usize = 15 * 60 ; 

pub fn internal_error(error : impl std::fmt::Display  )-> StatusCode{
    tracing::info!(%error,"Server listening");
    StatusCode::INTERNAL_SERVER_ERROR 
}


pub async fn login(
    State(state) : State<AppState>,
    Json(payload) : Json<LoginRequest>
)-> Result<Json<LoginChallengeResponse>, StatusCode>{

    if !state.developement {
    return Err(StatusCode::SERVICE_UNAVAILABLE);
}
    let email = payload.email; 

    let user = get_user_by_email_for_login(&state.pool, &email)
        .await.map_err(|e|internal_error(e))?;

    let Some((user_id, hashed_password)) = user else {
        return Err(StatusCode::UNAUTHORIZED);
    }; 

    let password = payload.password; 

    let is_password_matched = tokio::task::spawn_blocking(move || {
        verify_password(&password, &hashed_password)
    }).await.map_err(|error|internal_error(error))?; 

    if !is_password_matched{
        return Err(StatusCode::UNAUTHORIZED);
    }

    let (raw_code, hashed_code) = tokio::task::spawn_blocking(||{
        create_login_code().map_err(|e|return e.to_string())
    })
    .await
    .map_err(|e| internal_error(e))?
    .map_err(|e| internal_error(e))?;

    let expires_at = Utc::now() + Duration::minutes(10); 

    let challenge_id = create_challenge_id(&state.pool, user_id, hashed_code,  expires_at).await.map_err(internal_error)?; 

    tracing::info!(%email, %challenge_id , login_code = %raw_code ,"Developement Code");

    Ok(Json(LoginChallengeResponse{challenge_id }))
}

pub async fn verify_login(
   State(state) : State<AppState>, 
    Json(payload) : Json<ChallengeRequest>
)->Result<Json<ChallengeResponse>, StatusCode>{

    let challenge = get_challenge_for_login(&state.pool, payload.challenge_id).await.map_err(internal_error)?; 

    let Some(challenge) = challenge else{
         return Err(StatusCode::UNAUTHORIZED);
    }; 

    if challenge.consumed_at.is_some() || challenge.expires_at < Utc::now() || challenge.failed_attempts >= MAX_ATTEMPTS{
         return Err(StatusCode::UNAUTHORIZED);
    }

    let hasded_code_from_client = payload.code; 
    let code_verifier = challenge.code_verifier; 

    let is_verified = tokio::task::spawn_blocking(move || {
        verify_password(&hasded_code_from_client   , &code_verifier)
    }).await.map_err(|error|internal_error(error))?; 

    if !is_verified{
        store_failed_attempt(&state.pool, payload.challenge_id).await.map_err(internal_error)?;
        return Err(StatusCode::UNAUTHORIZED);    
    }

    let user_id = consume_challange_at(&state.pool, payload.challenge_id).await.map_err(internal_error)?; 

    let Some(user_id) = user_id else{
    return Err(StatusCode::UNAUTHORIZED);  
    }; 


    let jwt_token = issue_jwt(user_id, &state.jwtsecret)?; 

    Ok(Json(ChallengeResponse{
        jwt_token : jwt_token, 
        token_type : "Bearer".to_owned(), 
        expires_in : TIME_TO_LIVE_IN_SECONDS 
    }))


}


#[derive(Serialize,Deserialize)]
struct JWTClaims{
    sub : String, 
    iat : usize,
    exp : usize
}

pub fn issue_jwt(user_id : Uuid, secret : &str)-> Result<String, StatusCode>{

let issued_at = Utc::now().timestamp() as usize; 
let claims = JWTClaims{
    sub : user_id.to_string(), 
    iat : issued_at , 
    exp :issued_at + JWT_EXPIRATION_TIME
}; 

let secret_key = EncodingKey::from_secret(secret.as_bytes()).map_err(internal_error)?; 

encode(&&Header::new(Algorithm::HS256), &claims, &secret_key).map_err(internal_error)

}

