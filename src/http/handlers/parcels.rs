
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use utoipa::ToSchema;

use crate::models::{Parcel, User};

// ==================== SWAGGER DTOs ====================

#[allow(dead_code)]
#[derive(ToSchema)]
pub struct StoreParcelSchema {
    #[schema(example = "John Doe")]
    receiver_name: String,

    #[schema(example = "john@example.com")]
    receiver_email: String,

    #[schema(example = "Kathmandu, Nepal")]
    destination: String,
}
// ==================== LARAVEL INPUTS ====================

#[laravel::input(fills = Parcel)]
#[validate(authenticated)]
pub struct StoreParcel {
    #[validate(required, max_length(255))]
    receiver_name: String,

    #[transform(lowercase)]
    #[validate(required, email)]
    receiver_email: String,

    #[validate(required, max_length(255))]
    destination: String,
}

// ==================== INDEX API ====================

#[utoipa::path(
    get,
    path = "/api/parcels",
    tag = "Parcels",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "List of authenticated user's parcels"),
        (status = 401, description = "Unauthenticated")
    )
)]
pub async fn index(
    Authenticated(user): Authenticated<User>
) -> laravel::Result<Json<laravel::pagination::Paginator<Parcel>>> {

    let parcels = Parcel::query()
        .filter(Parcel::user_id.eq(user.id))
        .order_by(Parcel::id.desc())
        .paginate(15)
        .await?;

    Ok(Json(parcels))
}

// ==================== STORE API ====================

#[utoipa::path(
    post,
    path = "/api/parcels",
    tag = "Parcels",
    request_body = StoreParcelSchema,
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 201, description = "Parcel created successfully"),
        (status = 401, description = "Unauthenticated"),
        (status = 422, description = "Validation failed")
    )
)]
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreParcel>,
) -> laravel::Result<Created<Parcel>> {

    let parcel = create!(Parcel {
        user_id: user.id,
        tracking_code: tracking_code(),
        ..form
    }).await?;

    Ok(Created(parcel))
}

// ==================== SHOW API ====================

#[utoipa::path(
    get,
    path = "/api/parcels/{id}",
    tag = "Parcels",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = u64, Path, description = "Parcel ID")
    ),
    responses(
        (status = 200, description = "Parcel details"),
        (status = 401, description = "Unauthenticated"),
        (status = 404, description = "Parcel not found")
    )
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    parcel: Parcel,
) -> laravel::Result<Json<Parcel>> {

    ensure_owner(&parcel, &user)?;

    Ok(Json(parcel))
}

// ==================== UPDATE API ====================

#[utoipa::path(
    put,
    path = "/api/parcels/{id}",
    tag = "Parcels",
    request_body = StoreParcelSchema,
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = u64, Path, description = "Parcel ID")
    ),
    responses(
        (status = 200, description = "Parcel updated successfully"),
        (status = 401, description = "Unauthenticated"),
        (status = 404, description = "Parcel not found"),
        (status = 422, description = "Validation failed")
    )
)]
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut parcel: Parcel,
    Valid(form): Valid<StoreParcel>,
) -> laravel::Result<Json<Parcel>> {

    ensure_owner(&parcel, &user)?;

    update!(parcel {
        ..form
    }).await?;

    Ok(Json(parcel))
}

// ==================== DELETE API ====================

#[utoipa::path(
    delete,
    path = "/api/parcels/{id}",
    tag = "Parcels",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = u64, Path, description = "Parcel ID")
    ),
    responses(
        (status = 204, description = "Parcel deleted successfully"),
        (status = 401, description = "Unauthenticated"),
        (status = 404, description = "Parcel not found")
    )
)]
pub async fn delete(
    Authenticated(user): Authenticated<User>,
    parcel: Parcel,
) -> laravel::Result<NoContent> {

    ensure_owner(&parcel, &user)?;

    parcel.delete().await?;

    Ok(NoContent)
}

// ==================== HELPERS ====================

fn ensure_owner(parcel: &Parcel, user: &User) -> laravel::Result<()> {
    if parcel.user_id != user.id {
        return Err(laravel::abort(404));
    }

    Ok(())
}

fn tracking_code() -> String {
    format!("PCL-{}", str::random(10).to_uppercase())
}
