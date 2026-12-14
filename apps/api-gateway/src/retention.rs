use kohnex_storage::postgres::PgPool;
use std::time::Duration;

pub async fn run(pool: PgPool) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(3600)).await;
            tracing::info!("Running data retention cleanup...");

            let retain_audit_days: i64 = std::env::var("RETAIN_AUDIT_DAYS")
                .unwrap_or_else(|_| "90".into())
                .parse()
                .unwrap_or(90);
            let retain_risk_days: i64 = std::env::var("RETAIN_RISK_DAYS")
                .unwrap_or_else(|_| "365".into())
                .parse()
                .unwrap_or(365);
            let retain_ioc_days: i64 = std::env::var("RETAIN_IOC_DAYS")
                .unwrap_or_else(|_| "180".into())
                .parse()
                .unwrap_or(180);

            let deleted_audit =
                sqlx::query("DELETE FROM audit_logs WHERE created_at < NOW() - $1::interval")
                    .bind(format!("{} days", retain_audit_days))
                    .execute(&pool)
                    .await
                    .unwrap_or_default()
                    .rows_affected();

            let deleted_risk =
                sqlx::query("DELETE FROM risk_history WHERE recorded_at < NOW() - $1::interval")
                    .bind(format!("{} days", retain_risk_days))
                    .execute(&pool)
                    .await
                    .unwrap_or_default()
                    .rows_affected();

            let deactivated_iocs = sqlx::query(
                "UPDATE threat_intel_iocs SET active = FALSE WHERE expires_at IS NOT NULL AND expires_at < NOW() - $1::interval"
            )
                .bind(format!("{} days", retain_ioc_days))
                .execute(&pool)
                .await
                .unwrap_or_default()
                .rows_affected();

            tracing::info!(
                "Retention cleanup: {} audit_logs deleted, {} risk_history deleted, {} iocs deactivated",
                deleted_audit,
                deleted_risk,
                deactivated_iocs,
            );
        }
    });
}
