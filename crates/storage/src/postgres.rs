use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use std::path::Path;
use std::time::Duration;

pub use sqlx::postgres::PgPool;

pub async fn create_pool(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    let ssl_mode = if database_url.contains("localhost") || database_url.contains("127.0.0.1") {
        PgSslMode::Disable
    } else {
        PgSslMode::Prefer
    };

    let options: PgConnectOptions = database_url
        .parse::<PgConnectOptions>()
        .map_err(|e| sqlx::Error::Protocol(e.to_string()))?
        .ssl_mode(ssl_mode);

    PgPoolOptions::new()
        .max_connections(max_connections)
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .test_before_acquire(true)
        .connect_with(options)
        .await
}

pub async fn run_migrations(
    pool: &PgPool,
    migrations_path: &str,
) -> Result<(), sqlx::migrate::MigrateError> {
    let path = Path::new(migrations_path);
    if path.exists() {
        sqlx::migrate::Migrator::new(path).await?.run(pool).await
    } else {
        tracing::warn!("Migrations path does not exist: {migrations_path}");
        Ok(())
    }
}
