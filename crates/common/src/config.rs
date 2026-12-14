use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub nats_url: String,
    pub max_request_size: usize,
    pub rate_limit_per_minute: u64,
    pub jwt_secret: String,
    pub api_key: Option<String>,
    pub jwt_expiry_hours: i64,
    pub log_level: String,
    pub environment: String,
    pub llm_provider: String,
    pub llm_api_key: String,
    pub llm_model: String,
    pub llm_timeout_secs: u64,
    pub llm_rate_limit_per_minute: u64,
    pub llm_max_concurrent: u32,
    pub llm_cb_failure_threshold: u32,
    pub llm_cb_cooldown_secs: u64,
    pub cors_allowed_origin: String,
    pub bcrypt_cost: u32,
    pub webhook_timeout_secs: u64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .expect("SERVER_PORT must be a valid port number"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://kohnex:kohnex@localhost:5432/kohnex".into()),
            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into()),
            nats_url: env::var("NATS_URL").unwrap_or_else(|_| "nats://localhost:4222".into()),
            max_request_size: env::var("MAX_REQUEST_SIZE")
                .unwrap_or_else(|_| "262144".into())
                .parse()
                .expect("MAX_REQUEST_SIZE must be a valid number"),
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "120".into())
                .parse()
                .expect("RATE_LIMIT_PER_MINUTE must be a valid number"),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "kohnex-dev-secret-change-in-production".into()),
            api_key: env::var("API_KEY").ok().filter(|k| !k.is_empty()),
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".into())
                .parse()
                .expect("JWT_EXPIRY_HOURS must be a valid number"),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into()),
            environment: env::var("ENVIRONMENT").unwrap_or_else(|_| "development".into()),
            llm_provider: env::var("LLM_PROVIDER").unwrap_or_else(|_| "openai".into()),
            llm_api_key: env::var("LLM_API_KEY").unwrap_or_else(|_| String::new()),
            llm_model: env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4".into()),
            llm_timeout_secs: env::var("LLM_TIMEOUT_SECS")
                .unwrap_or_else(|_| "30".into())
                .parse()
                .expect("LLM_TIMEOUT_SECS must be a valid number"),
            llm_rate_limit_per_minute: env::var("LLM_RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "100".into())
                .parse()
                .expect("LLM_RATE_LIMIT_PER_MINUTE must be a valid number"),
            llm_max_concurrent: env::var("LLM_MAX_CONCURRENT")
                .unwrap_or_else(|_| "10".into())
                .parse()
                .expect("LLM_MAX_CONCURRENT must be a valid number"),
            llm_cb_failure_threshold: env::var("LLM_CB_FAILURE_THRESHOLD")
                .unwrap_or_else(|_| "5".into())
                .parse()
                .expect("LLM_CB_FAILURE_THRESHOLD must be a valid number"),
            llm_cb_cooldown_secs: env::var("LLM_CB_COOLDOWN_SECS")
                .unwrap_or_else(|_| "30".into())
                .parse()
                .expect("LLM_CB_COOLDOWN_SECS must be a valid number"),
            cors_allowed_origin: env::var("CORS_ALLOWED_ORIGIN")
                .unwrap_or_else(|_| "https://kaal.kohnex.io".into()),
            bcrypt_cost: env::var("BCRYPT_COST")
                .unwrap_or_else(|_| "12".into())
                .parse()
                .expect("BCRYPT_COST must be a valid number"),
            webhook_timeout_secs: env::var("WEBHOOK_TIMEOUT_SECS")
                .unwrap_or_else(|_| "10".into())
                .parse()
                .expect("WEBHOOK_TIMEOUT_SECS must be a valid number"),
        }
    }

    pub fn is_production(&self) -> bool {
        self.environment == "production"
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        if self.server_port == 0 {
            errors.push("SERVER_PORT must be > 0".into());
        }
        if !self.database_url.starts_with("postgres://")
            && !self.database_url.starts_with("postgresql://")
        {
            errors.push("DATABASE_URL must start with postgres:// or postgresql://".into());
        }
        if !self.redis_url.starts_with("redis://") && !self.redis_url.starts_with("rediss://") {
            errors.push("REDIS_URL must start with redis:// or rediss://".into());
        }
        if !self.nats_url.starts_with("nats://") {
            errors.push("NATS_URL must start with nats://".into());
        }
        if self.max_request_size < 1024 {
            errors.push("MAX_REQUEST_SIZE must be at least 1024".into());
        }
        if self.rate_limit_per_minute == 0 {
            errors.push("RATE_LIMIT_PER_MINUTE must be > 0".into());
        }
        if self.jwt_secret.contains("change-me")
            || self.jwt_secret.contains("change-in-production")
            || self.jwt_secret.contains("dev-secret")
        {
            errors.push("JWT_SECRET must be changed from the default value".into());
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
