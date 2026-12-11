use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::auth;
use crate::http::handlers::swagger;
use crate::http::handlers::users;
use crate::http::handlers::parcels;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", auth::register);
    route.post("/login", auth::login);

    route.get("/users", users::index);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", auth::me);

        route.get("/parcels",parcels::index);
        route.post("/parcels",parcels::store);
        route.get("/parcels/{parcel}",parcels::show);
        route.put("/parcels/{parcel}",parcels::update);
        route.delete("/parcels/{parcel}",parcels::delete);
    });


    route.get("/swagger-ui", swagger::swagger_ui_index);

    // Swagger static assets (served by filename)
    route.get("/{asset}", swagger::swagger_ui);

    route.get("/api-docs/openapi.json", swagger::openapi_json);


    route.fallback(async || laravel::abort(404));
}
