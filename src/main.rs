pub mod atoms;
pub mod extractor;
pub mod proxy;
pub mod utils;

use crate::extractor::extract_basic_gotos::extract_basic_gotos;
use crate::proxy::api::ProxyProvider;
use crate::proxy::iploop::IpLoopProxy;
use crate::utils::setup_tracing::setup_tracing_with_level;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, post, web};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::metadata::LevelFilter;

#[derive(Deserialize)]
struct SerpResolveInput {
    html: String,
    proxy_provider: String,
}

#[derive(Serialize)]
struct SerpResolveOutput {
    html: String,
    proxy: String,
    resolved: HashMap<String, String>,
}

#[derive(Serialize)]
struct SerpResolveOutputError {
    error: String,
}

#[post("/resolve")]
async fn resolve(req: web::Json<SerpResolveInput>) -> impl Responder {
    let iploop = IpLoopProxy {
        country: None,
        state: None,
        city: None,
        session_id: None,
        user_id: "".to_string(),
        password: "".to_string(),
    };

    let found_gotos = extract_basic_gotos(req.html.clone());
    if let Err(e) = found_gotos {
        return HttpResponse::Created().json(SerpResolveOutputError {
            error: format!("{}", e).to_string(),
        });
    }
    let found_gotos = found_gotos.unwrap();

    let mut resolved = HashMap::new();
    for goto_struct in found_gotos {
        resolved.insert(goto_struct.goto_link_original, goto_struct.data_chal);
    }

    HttpResponse::Created().json(SerpResolveOutput {
        html: "".to_string(),
        proxy: iploop.connection_string(),
        resolved,
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    setup_tracing_with_level(LevelFilter::INFO);

    HttpServer::new(|| App::new().service(resolve))
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}
