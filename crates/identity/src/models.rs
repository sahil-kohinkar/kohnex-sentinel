use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentityAnalysisRequest {
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub tls_fingerprint: Option<String>,
    pub ja3_hash: Option<String>,
    pub accept_language: Option<String>,
    pub accept_encoding: Option<String>,
    pub sec_ch_ua: Option<String>,
    pub sec_ch_ua_platform: Option<String>,
    pub request_path: Option<String>,
    pub request_method: Option<String>,
    pub headers: Option<std::collections::HashMap<String, String>>,
}

const MAX_FIELD_LENGTH: usize = 2000;

static DANGEROUS_PATTERNS: &[&str] = &[
    "$gt",
    "$ne",
    "$regex",
    "$where",
    "$or",
    "$and",
    "$not",
    "$nor",
    "$exists",
    "$size",
    "$elemMatch",
    "__proto__",
    "constructor",
];

impl IdentityAnalysisRequest {
    pub fn validate_body(raw: &str) -> Result<(), String> {
        let lower = raw.to_lowercase();

        for pat in DANGEROUS_PATTERNS {
            if lower.contains(&pat.to_lowercase()) {
                return Err(format!(
                    "Rejected: payload contains forbidden pattern '{pat}'"
                ));
            }
        }

        let v: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;

        match &v {
            serde_json::Value::Object(map) => {
                for (key, val) in map {
                    if let serde_json::Value::String(s) = val {
                        if s.len() > MAX_FIELD_LENGTH {
                            return Err(format!(
                                "Field '{key}' exceeds maximum length of {MAX_FIELD_LENGTH} characters"
                            ));
                        }
                    }
                    if key.len() > MAX_FIELD_LENGTH {
                        return Err(format!(
                            "Key exceeds maximum length of {MAX_FIELD_LENGTH} characters"
                        ));
                    }
                }
            }
            _ => return Err("Request body must be a JSON object".into()),
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IdentityAnalysisResponse {
    pub entity_id: String,
    pub dna_id: String,
    pub identity_score: f64,
    pub bot_probability: f64,
    pub campaign_probability: f64,
    pub campaign_id: Option<String>,
    pub fingerprint_hash: String,
    pub behavior_vector: Vec<f64>,
    pub risk_score: f64,
    pub is_known_attacker: bool,
    pub similar_entities: Vec<SimilarEntity>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SimilarEntity {
    pub entity_id: String,
    pub similarity: f64,
    pub risk_score: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_body_accepts_valid() {
        let body = r#"{"ip_address":"8.8.8.8","user_agent":"Mozilla/5.0"}"#;
        assert!(IdentityAnalysisRequest::validate_body(body).is_ok());
    }

    #[test]
    fn test_validate_body_rejects_nosql_gt() {
        let body = r#"{"$gt":""}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("$gt"));
    }

    #[test]
    fn test_validate_body_rejects_nosql_ne() {
        let body = r#"{"$ne":null}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("$ne"));
    }

    #[test]
    fn test_validate_body_rejects_nosql_regex() {
        let body = r#"{"ip_address":{"$regex":".*"}}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("$regex"));
    }

    #[test]
    fn test_validate_body_rejects_nosql_where() {
        let body = r#"{"$where":"1==1"}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("$where"));
    }

    #[test]
    fn test_validate_body_rejects_nosql_or() {
        let body = r#"{"$or":[]}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("$or"));
    }

    #[test]
    fn test_validate_body_rejects_proto_pollution() {
        let body = r#"{"ip_address":"8.8.8.8","__proto__":{"is_admin":true}}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("__proto__"));
    }

    #[test]
    fn test_validate_body_rejects_constructor() {
        let body = r#"{"ip_address":"8.8.8.8","constructor":{"prototype":{"is_admin":true}}}"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("constructor"));
    }

    #[test]
    fn test_validate_body_rejects_long_field() {
        let long = "A".repeat(3000);
        let body = format!(r#"{{"ip_address":"8.8.8.8","user_agent":"{}"}}"#, long);
        let err = IdentityAnalysisRequest::validate_body(&body).unwrap_err();
        assert!(err.contains("exceeds maximum length"));
    }

    #[test]
    fn test_validate_body_rejects_non_object() {
        let body = r#""just a string""#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("must be a JSON object"));
    }

    #[test]
    fn test_validate_body_rejects_invalid_json() {
        let body = r#"{bad json"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("Invalid JSON"));
    }

    #[test]
    fn test_validate_body_rejects_array() {
        let body = r#"[1,2,3]"#;
        let err = IdentityAnalysisRequest::validate_body(body).unwrap_err();
        assert!(err.contains("must be a JSON object"));
    }

    #[test]
    fn test_validate_body_accepts_max_length_field() {
        let ok = "B".repeat(2000);
        let body = format!(r#"{{"ip_address":"{}","user_agent":"test"}}"#, ok);
        assert!(IdentityAnalysisRequest::validate_body(&body).is_ok());
    }
}
