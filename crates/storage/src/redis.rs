use redis::aio::ConnectionManager;
use redis::RedisResult;
use std::time::Duration;

#[derive(Clone)]
pub struct RedisClient {
    connection_manager: ConnectionManager,
}

impl RedisClient {
    pub async fn new(redis_url: &str) -> RedisResult<Self> {
        let client = redis::Client::open(redis_url)?;
        let connection_manager = ConnectionManager::new(client).await?;
        Ok(Self { connection_manager })
    }

    pub async fn set_with_ttl(
        &mut self,
        key: &str,
        value: &str,
        ttl_seconds: u64,
    ) -> RedisResult<()> {
        let ttl = Duration::from_secs(ttl_seconds);
        redis::cmd("SET")
            .arg(key)
            .arg(value)
            .arg("EX")
            .arg(ttl.as_secs())
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn get(&mut self, key: &str) -> RedisResult<Option<String>> {
        redis::cmd("GET")
            .arg(key)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn exists(&mut self, key: &str) -> RedisResult<bool> {
        redis::cmd("EXISTS")
            .arg(key)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn delete(&mut self, key: &str) -> RedisResult<()> {
        redis::cmd("DEL")
            .arg(key)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn ping(&mut self) -> RedisResult<()> {
        redis::cmd("PING")
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn publish(&mut self, channel: &str, message: &str) -> RedisResult<()> {
        redis::cmd("PUBLISH")
            .arg(channel)
            .arg(message)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn zadd(&mut self, key: &str, score: f64, member: &str) -> RedisResult<()> {
        redis::cmd("ZADD")
            .arg(key)
            .arg(score)
            .arg(member)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn zremrangebyscore(
        &mut self,
        key: &str,
        min: f64,
        max: f64,
    ) -> RedisResult<u64> {
        let min_str = if min == f64::NEG_INFINITY {
            "-inf".to_string()
        } else {
            min.to_string()
        };
        let max_str = if max == f64::INFINITY {
            "+inf".to_string()
        } else {
            max.to_string()
        };
        redis::cmd("ZREMRANGEBYSCORE")
            .arg(key)
            .arg(&min_str)
            .arg(&max_str)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn zcard(&mut self, key: &str) -> RedisResult<u64> {
        redis::cmd("ZCARD")
            .arg(key)
            .query_async(&mut self.connection_manager)
            .await
    }

    pub async fn expire(&mut self, key: &str, seconds: u64) -> RedisResult<()> {
        redis::cmd("EXPIRE")
            .arg(key)
            .arg(seconds as i64)
            .query_async(&mut self.connection_manager)
            .await
    }
}
