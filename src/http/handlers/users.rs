use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

#[laravel::query]
pub struct UserIndex {
    search: Option<String>,
    size: Option<u64>,
    page: Option<u64>,
}

#[derive(Serialize)]
pub struct UserDto {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<User> for UserDto {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            email_verified_at: user.email_verified_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/users",
    tag = "Users",
    responses(
        (status = 200, description = "List users")
    )
)]
pub async fn index(Query(filters): Query<UserIndex>) -> laravel::Result<Json<Paginator<UserDto>>> {
    let size = filters.size.unwrap_or(10);
    let page = filters.page.unwrap_or(1);

    let search = filters
        .search
        .as_ref()
        .map(|term| User::name.contains(term) | User::email.contains(term));

    let users = User::query()
        .filter(search)
        .order_by(User::id)
        .paginate(size)
        .page(Some(page))
        .await?
        .map(UserDto::from);

    Ok(Json(users))
}