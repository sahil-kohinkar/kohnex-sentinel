use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct LlmSecurityRuleRow {
    pub id: Uuid,
    pub rule_type: String,
    pub pattern: String,
    pub action: String,
    pub severity: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug)]
pub struct CreateLlmSecurityRule {
    pub rule_type: String,
    pub pattern: String,
    pub action: String,
    pub severity: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LlmRuleRepository {
    pool: PgPool,
}

impl LlmRuleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        rule: &CreateLlmSecurityRule,
    ) -> Result<LlmSecurityRuleRow, sqlx::Error> {
        let row = sqlx::query_as::<_, LlmSecurityRuleRow>(
            r#"
            INSERT INTO llm_security_rules (rule_type, pattern, action, severity, description)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, rule_type, pattern, action, severity, description, enabled, created_at
            "#,
        )
        .bind(&rule.rule_type)
        .bind(&rule.pattern)
        .bind(&rule.action)
        .bind(&rule.severity)
        .bind(&rule.description)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn list_all(&self) -> Result<Vec<LlmSecurityRuleRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LlmSecurityRuleRow>(
            r#"
            SELECT id, rule_type, pattern, action, severity, description, enabled, created_at
            FROM llm_security_rules
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM llm_security_rules WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn toggle(&self, id: Uuid) -> Result<LlmSecurityRuleRow, sqlx::Error> {
        let row = sqlx::query_as::<_, LlmSecurityRuleRow>(
            r#"
            UPDATE llm_security_rules SET enabled = NOT enabled WHERE id = $1
            RETURNING id, rule_type, pattern, action, severity, description, enabled, created_at
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_active_by_type(
        &self,
        rule_type: &str,
    ) -> Result<Vec<LlmSecurityRuleRow>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LlmSecurityRuleRow>(
            r#"
            SELECT id, rule_type, pattern, action, severity, description, enabled, created_at
            FROM llm_security_rules
            WHERE enabled = true AND rule_type = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(rule_type)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}
