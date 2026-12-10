use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::User;

#[laravel::query]
pub struct UserIndex {
    search: Option<String>,
    size: Option<u64>,
    page: Option<u64>,
}

pub async fn index(Query(filters): Query<UserIndex>) -> laravel::Result<Json<Paginator<User>>> {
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
        .await?;

    Ok(Json(users))
}
