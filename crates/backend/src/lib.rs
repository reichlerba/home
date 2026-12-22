mod auth;
mod database;
mod routes;
mod services;

use worker::{Context, Env, Request, Response, Result, ScheduleContext, ScheduledEvent, event};

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    routes::handle(&mut req, &env).await
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) -> Result<()> {
    // Clean up purchased grocery items independently of page visits.
    services::grocery::cleanup_expired(&env).await?;

    // Preserve the existing push-notification dispatch.
    services::push::dispatch_due_notifications(&env).await?;

    Ok(())
}
