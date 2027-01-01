use actix_web::{
    HttpRequest, HttpResponse, Responder,
    web::{self, ServiceConfig, scope},
};
use serde::Serialize;

use crate::{routes::view_routers, utils::app_state::AppState};

pub fn view_factory(app: &mut ServiceConfig) {
    app.route("/about", web::get().to(about))
        .service(scope("/v1").configure(view_routers));
}

pub async fn about(req: HttpRequest, app_data: web::Data<AppState>) -> impl Responder {
    let path = req.path();
    let method = req.method();
    tracing::info!("-->\t {method} {path}");

    #[derive(Serialize)]
    struct AboutResponse {
        message: String,
    }
    let message = format!(
        "I am merchant client running on ::{}",
        app_data.config().port()
    );
    HttpResponse::Ok().json(AboutResponse { message })
}
