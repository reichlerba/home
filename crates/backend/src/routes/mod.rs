use worker::{console_error, Cors, Env, Method, Response, Result};

use crate::database;

fn cors() -> Cors {
    Cors::default()
        .with_origins(["https://reichlerba.github.io"])
        .with_methods([
            Method::Get,
            Method::Post,
            Method::Put,
            Method::Patch,
            Method::Delete,
            Method::Options,
        ])
        .with_allowed_headers([
            "Content-Type",
            "Authorization",
        ])
        .with_max_age(86400)
}

pub async fn handle(
    method: &str,
    path: &str,
    env: &Env,
) -> Result<Response> {
    let response = match (method, path) {
        ("OPTIONS", _) => {
            Response::empty().map(|response| response.with_status(204))
        }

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
    }?;

    response.with_cors(&cors())
}