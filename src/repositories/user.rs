use axum::{Json, extract::State, http::StatusCode};
use sqlx::{PgPool, error};
use uuid::Uuid;

use crate::{domain::Role, dto::{CreateUserRequest, GetAllUserResponse}, password::hash_passowrd, state::AppState};

pub async fn create_user_if_not_already_created(
    pool: &PgPool,
    name: String,
    email: String,
    password: String,
    role: Role,
) -> Result<bool, Box<dyn std::error::Error>> {

    let role = match role {
        Role::Admin => "admin",
        Role::Staff=> "staff",
    };

    let hash = hash_passowrd(password.as_str())?; 

    let result = sqlx::query(
        r#"
        INSERT INTO users (id, full_name, email, password_hash, role)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (email) DO NOTHING
        "#
    ).bind(Uuid::new_v4()).bind(name).bind(email).bind(hash).bind(role).execute(pool).await?; 

    Ok(result.rows_affected()==1)
}


pub async fn create_user(
    State(state) : State<AppState>,
    Json(payload) : Json<CreateUserRequest>
)-> StatusCode{

    match create_user_if_not_already_created(&state.pool, payload.name, payload.email, payload.password, payload.role).await {
        Ok(true)=> StatusCode::CREATED,
        Ok(false)=> StatusCode::CONFLICT,
        Err(e)=>{
            tracing::error!(%e,"Failed to create user"); 
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub async fn get_all_users(
    pool : &PgPool
)-> Result<Vec<(Uuid,String,String,String)>,sqlx::error::Error>{

     sqlx::query_as::<_,(Uuid,String,String,String)>(
        r#"
        SELECT id, full_name, email, role::text
        FROM public.users
        ORDER BY created_at DESC
        LIMIT 100
        "#

    ).fetch_all(pool).await
}

pub async fn get_users(
    State(state) : State<AppState>
)-> Result<Json<Vec<GetAllUserResponse>>,StatusCode>{

    let rows = get_all_users(&state.pool).await.map_err(|error|{
        tracing::error!(%error,"Failed to create user"); 
            StatusCode::INTERNAL_SERVER_ERROR
    })?; 

    let users = rows.into_iter().map(|(id, name, email, role) |{
        GetAllUserResponse{
            id,name,email,role
        }
    }).collect();

    Ok(Json(users))
}

pub async fn get_user_by_email_for_login(
    pool : &PgPool,
    email : &str
)-> Result<Option<(Uuid,String)>,sqlx::error::Error>{
     sqlx::query_as::<_,(Uuid,String)>(
        r#"
        SELECT id, password_hash
        FROM public.users
        WHERE email = $1
        "#
    )
    .bind(email)
    .fetch_optional(pool).await
}



