use laravel::prelude::*;
use serde_json::json;
use laravel::auth::Authenticate;

use crate::http::guards::ApiTokens;
use crate::http::handlers::auth;


pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register",auth::register);
    route.post("/login",auth::login);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route|{
        route.get("/me", auth::me);
    });
    route.fallback(async || laravel::abort(404));
}
