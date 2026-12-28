pub mod atoms;
mod engine;
pub mod extractor;
pub mod proxy;
pub mod resolver;
pub mod sandbox;
pub mod utils;
pub mod vector;
pub mod handlers;

use crate::utils::setup_tracing::setup_tracing_with_level;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, post, web};
use tracing::metadata::LevelFilter;
use crate::handlers::resolve::resolve;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    setup_tracing_with_level(LevelFilter::INFO);

    HttpServer::new(|| App::new().service(resolve))
        .bind(("0.0.0.0", 8337))?
        .run()
        .await
}
