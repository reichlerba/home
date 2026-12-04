use worker::{Env, Result};

/// Executes a minimal query to verify that the D1 binding is accessible.
pub async fn connection_probe(env: &Env) -> Result<Option<i32>> {
    let db = env.d1("database")?;

    db.prepare("SELECT 1 AS value")
        .first::<i32>(Some("value"))
        .await
}
