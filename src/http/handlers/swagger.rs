
use std::sync::Arc;

use laravel::axum::{
    body::Body,
    extract::Path,
    http::{header::CONTENT_TYPE, StatusCode},
    response::Response,
    Json,
};

use utoipa::OpenApi;
use utoipa_swagger_ui::Config;

use crate::openapi::ApiDoc;

pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub async fn swagger_ui_index() -> Result<Response, StatusCode> {
    swagger_ui_asset("index.html").await
}

pub async fn swagger_ui(
    Path(path): Path<String>,
) -> Result<Response, StatusCode> {
    swagger_ui_asset(&path).await
}

async fn swagger_ui_asset(path: &str) -> Result<Response, StatusCode> {
    let config = Arc::new(
        Config::from("/api/api-docs/openapi.json")
    );

    let file = utoipa_swagger_ui::serve(path, config)
        .map_err(|_| StatusCode::NOT_FOUND)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, file.content_type)
        .header("X-Content-Type-Options", "nosniff")
        .body(Body::from(file.bytes.to_vec()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
