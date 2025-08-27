static POOL: std::sync::OnceLock<sqlx::PgPool> = std::sync::OnceLock::new();

pub async fn init_db_pool(database_url: &str) -> Result<(), sqlx::Error> {
    dotenv().ok(); // Loads .env file
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    POOL.set(pool).ok();
}

pub fn get_pool() -> &'static sqlx::PgPool {
    POOL.get().expect("Database pool not initialized")
}
