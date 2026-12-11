use laravel::hash::{self, Password};
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use crate::http::guards::hash_token;
use crate::models::User;

// ==================== SWAGGER DTOs ====================

#[allow(dead_code)]
#[derive(ToSchema)]
pub struct RegisterSchema {
    #[schema(example = "John")]
    name: String,

    #[schema(example = "john@example.com")]
    email: String,

    #[schema(example = "password123", format = "password")]
    password: String,
}

#[allow(dead_code)]
#[derive(ToSchema)]
pub struct LoginSchema {
    #[schema(example = "john@example.com")]
    email: String,

    #[schema(example = "password123", format = "password")]
    password: String,
}

// ==================== LARAVEL INPUTS ====================

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,

    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,

    #[validate(required, password)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,

    #[validate(required)]
    password: Password,
}

// ==================== AUTH DTOs ====================

#[derive(Serialize)]
pub struct AuthUser {
    pub id: u64,
    pub name: String,
    pub email: String,
    // pub email_verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<User> for AuthUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            // email_verified_at: user.email_verified_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: AuthUser,
}


// ==================== REGISTER API ====================

#[utoipa::path(
    post,
    path = "/api/register",
    tag = "Authentication",
    request_body = RegisterSchema,
    responses(
        (status = 201, description = "User registered successfully"),
        (status = 422, description = "Validation failed")
    )
)]
pub async fn register(
    Valid(form): Valid<Register>
) -> laravel::Result<Created<AuthResponse>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password
    }).await?;

    Ok(Created(issue_token(user).await?))
}

// ==================== LOGIN API ====================

#[utoipa::path(
    post,
    path = "/api/login",
    tag = "Authentication",
    request_body = LoginSchema,
    responses(
        (status = 200, description = "Login successful"),
        (status = 401, description = "Invalid email or password"),
        (status = 422, description = "Validation failed")
    )
)]
pub async fn login(
    Valid(form): Valid<Login>
) -> laravel::Result<Json<AuthResponse>> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    match user {
        Some(user) if hash::check(&form.password, &user.password).await => {
            Ok(Json(issue_token(user).await?))
        }
        _ => Err(laravel::abort(401)),
    }
}

// ==================== CURRENT USER API ====================

#[utoipa::path(
    get,
    path = "/api/me",
    tag = "Authentication",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Current authenticated user"),
        (status = 401, description = "Unauthenticated")
    )
)]
pub async fn me(
    Authenticated(user): Authenticated<User>
) -> Json<AuthUser> {
    Json(user.into())
}

// ==================== ISSUE TOKEN ====================

async fn issue_token(mut user: User) -> laravel::Result<AuthResponse> {
    let token = str::random(40);

    update!(user {
        api_token: hash_token(&token)
    }).await?;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}
