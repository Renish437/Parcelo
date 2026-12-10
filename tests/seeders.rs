use laravel::testing::prelude::*;

use app::seeders;

#[laravel::test]
async fn the_database_seeder_creates_the_test_user_and_30_factory_users(app: Application) {
    app.seed(seeders::database).await;

    app.assert_database_count("users", 31).await;
}
