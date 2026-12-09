use std::error::Error;

use axum::Json;
use chrono::{Date, DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::password::hash_passowrd;

pub async fn create_challenge_id(
    pool : &PgPool, 
    user_id : Uuid,
    code_verifier : String,
    expries_at : DateTime<Utc>
)-> Result<Uuid,Box<dyn std::error::Error>>{  
    let challenge_id = Uuid::new_v4(); 
     let result = sqlx::query(
       r#"
        INSERT INTO public.login_challenges
            (id, user_id, code_verifier, expires_at)
        VALUES ($1, $2, $3, $4)
        "#
    ).bind(challenge_id).bind(user_id).bind(code_verifier).bind(expries_at).execute(pool).await?; 

    Ok(challenge_id)
}


pub fn create_login_code()-> Result<(String, String), Box<dyn Error>>{

    let raw_code = uuid::Uuid::new_v4().simple().to_string(); 
    let hashed_code = hash_passowrd(&raw_code)?; 

    Ok((raw_code, hashed_code))
}


#[derive(sqlx::FromRow)]
pub struct ChallengeResponse{
    pub user_id : Uuid,
    pub code_verifier: String,
    pub expires_at : DateTime<Utc>,
    pub consumed_at : Option<DateTime<Utc>>,
    pub failed_attempts : i32
}

pub async fn get_challenge_for_login(
    pool : &PgPool, 
    challange_id : Uuid
)-> Result<Option<ChallengeResponse>, sqlx::Error>{

    sqlx::query_as::<_,ChallengeResponse>(
         r#"
        SELECT user_id, code_verifier, expires_at, consumed_at, failed_attempts
        FROM public.login_challenges
        WHERE id = $1
        "#,
    )
    .bind(challange_id)
    .fetch_optional(pool).await
}

pub async fn consume_challange_at(
    pool : &PgPool,
    challange_id : Uuid
)-> Result<Option<Uuid>,sqlx::Error>{

    sqlx::query_scalar::<_,Uuid>(
        r#"
        UPDATE public.login_challenges
        SET consumed_at = now()
        WHERE id = $1
          AND consumed_at IS NULL
          AND expires_at > now()
          AND failed_attempts < 5
        RETURNING user_id
        "#,
    ).bind(challange_id).fetch_optional(pool).await
}

pub async fn store_failed_attempt(
    pool : &PgPool,
    challange_id : Uuid
)-> Result<(), sqlx::Error>{
    sqlx::query(
        r#"
        UPDATE public.login_challenges
        SET failed_attempts = failed_attempts + 1
        WHERE id = $1
          AND consumed_at IS NULL
          AND expires_at > now()
          AND failed_attempts < 5
        "#,
    ).bind(challange_id).execute(pool).await?;

    Ok(())
}