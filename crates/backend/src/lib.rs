mod auth;
mod database;
mod routes;
mod services;

use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let method = req.method().to_string();
    let path = req.path();

    routes::handle(&method, &path, &env).await
}