use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn the_users_api_defaults_to_size_10_and_page_1(app: Application) -> laravel::Result<()> {
    create!(User::factory() { name: "Alice", email: "alice@example.com" }).await?;
    create!(User::factory() { name: "Bob", email: "bob@example.com" }).await?;

    app.get("/api/users")
        .await
        .assert_ok()
        .assert_json_path("per_page", 10)
        .assert_json_path("current_page", 1)
        .assert_json_count_at("data", 2);

    Ok(())
}

#[laravel::test]
async fn the_users_api_accepts_size_and_page(app: Application) -> laravel::Result<()> {
    for (name, email) in [
        ("Alice", "alice@example.com"),
        ("Bob", "bob@example.com"),
        ("Carol", "carol@example.com"),
        ("Dan", "dan@example.com"),
        ("Eve", "eve@example.com"),
    ] {
        create!(User::factory() { name: name, email: email }).await?;
    }

    app.get("/api/users?size=2&page=2")
        .await
        .assert_ok()
        .assert_json_path("per_page", 2)
        .assert_json_path("current_page", 2)
        .assert_json_count_at("data", 2)
        .assert_json_path("total", 5);

    Ok(())
}

#[laravel::test]
async fn the_users_api_searches_users(app: Application) -> laravel::Result<()> {
    create!(User::factory() { name: "Alice", email: "alice@example.com" }).await?;
    create!(User::factory() { name: "Bob", email: "bob@example.com" }).await?;

    app.get("/api/users?search=Ali")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.name", "Alice");

    Ok(())
}
