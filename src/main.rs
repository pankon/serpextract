pub mod proxy;

use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct SerpResolveInput {
    html: String,
    proxy_provider: String
}

#[derive(Serialize)]
struct SerpResolveOutput {
    html: String,
    proxy: String,
    resolved: Vec<String>,
}


#[post("/resolve")]
async fn resolve(req: web::Json<SerpResolveInput>) -> impl Responder {
    HttpResponse::Created().json(SerpResolveOutput{
        html: "".to_string(),
        proxy: "".to_string(),
        resolved: vec![],
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(resolve))
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}
