mod auth;
mod database;
mod routes;
mod services;

use worker::*;

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    routes::handle(&mut req, &env).await
}
