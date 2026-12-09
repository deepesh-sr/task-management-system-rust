use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{Priority, Role, Status};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginChallengeResponse {
    pub challenge_id: Uuid,
}

#[derive(Deserialize)]
pub struct ChallengeRequest {
    pub challenge_id: Uuid,
    pub code: String,
}

#[derive(Serialize)]
pub struct ChallengeResponse {
    pub jwt_token: String,
    pub token_type: String,
    pub expires_in: u64,
}

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: Status,
    pub priority: Priority,
}

#[derive(Deserialize)]
pub struct AssignTaskRequest {
    pub task_ids: Vec<Uuid>,
    pub assigned_to: Uuid,
}

#[derive(Serialize)]
pub struct TaskResponse {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub priority: Priority,
    pub created_by_id: Uuid,
    pub assigned_to_id: Option<Uuid>,
}

#[derive(Serialize)]
pub struct TasksUserResponse {
    pub email: String,
    pub role: Role,
}

#[derive(Serialize)]
pub struct TasksSummaryResponse {
    pub total_assigned_tasks: usize,
}

#[derive(Serialize)]
pub struct CacheResponse {
    pub hit: bool,
}

#[derive(Serialize)]
pub struct ViewMyTasksResponse {
    pub user: TasksUserResponse,
    pub tasks: Vec<TaskResponse>,
    pub summary: TasksSummaryResponse,
    pub cache: CacheResponse,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: Role,
}


#[derive(Serialize)]
pub struct GetAllUserResponse{
    pub id : Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
}