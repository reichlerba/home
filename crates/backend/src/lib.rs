mod auth;
mod database;
mod routes;
mod services;

use worker::*;

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    routes::handle(&mut req, &env).await
}

#[event(scheduled)]
async fn scheduled(
    _event: ScheduledEvent,
    env: Env,
    _ctx: ScheduleContext,
) -> Result<()> {
    services::push::dispatch_due_notifications(&env).await
}
