use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, web};
use serde::Serialize;

use crate::utils::{app_state::AppState, error::MerchantClientErr};

pub async fn run(
    server_addr: &str,
    server_port: u16,
    server_workers: usize,
    app_state: web::Data<AppState>,
) -> Result<(), MerchantClientErr> {
    HttpServer::new(move || {
        App::new()
            .default_service(web::route().to(not_found))
            .app_data(app_state.clone())
    })
    .workers(server_workers)
    .bind(format!("{}:{}", server_addr, server_port))?
    .run()
    .await?;

    Ok(())
}

async fn not_found(req: HttpRequest) -> impl Responder {
    let path = req.path();
    let method = req.method();
    tracing::error!("-->\t {method} {path} NOT FOUND.");

    #[derive(Serialize)]
    struct ApiError<'a> {
        status: u16,
        error: &'a str,
        message: &'a str,
    }

    HttpResponse::NotFound().json(ApiError {
        status: 404,
        error: "Not Found",
        message: "No API route found!",
    })
}
