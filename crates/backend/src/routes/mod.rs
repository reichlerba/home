use worker::{console_error, Env, Response, Result};

use crate::database;

pub async fn handle(
    method: &str,
    path: &str,
    env: &Env,
) -> Result<Response> {
    match (method, path) {
        ("GET", "/api/health") => {
            Response::from_json(&serde_json::json!({
                "status": "ok"
            }))
        }

        ("GET", "/api/db-test") => {
            match database::connection_probe(env).await {
                Ok(Some(1)) => {
                    Response::from_json(&serde_json::json!({
                        "status": "ok",
                        "database": "connected",
                        "result": 1
                    }))
                }

                Ok(_) => {
                    Response::from_json(&serde_json::json!({
                        "status": "error",
                        "database": "unexpected query result"
                    }))
                    .map(|response| response.with_status(500))
                }

                Err(error) => {
                    console_error!("D1 connection probe failed: {:?}", error);

                    Response::from_json(&serde_json::json!({
                        "status": "error",
                        "database": "query failed"
                    }))
                    .map(|response| response.with_status(500))
                }
            }
        }

        ("GET", _) => {
            Response::from_json(&serde_json::json!({
                "error": "not found"
            }))
            .map(|response| response.with_status(404))
        }

        _ => {
            Response::from_json(&serde_json::json!({
                "error": "method not allowed"
            }))
            .map(|response| response.with_status(405))
        }
    }
}