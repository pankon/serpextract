pub mod atoms;
mod engine;
pub mod extractor;
pub mod proxy;
pub mod resolver;
pub mod sandbox;
pub mod utils;
pub mod vector;

use crate::atoms::goto_info::GotoInfo;
use crate::extractor::extract_basic_gotos::extract_basic_gotos;
use crate::extractor::extract_injected_html::extract_injected_html;
use crate::extractor::unpack::unpack;
use crate::proxy::api::ProxyProvider;
use crate::proxy::iploop::IpLoopProxy;
use crate::resolver::resolve_gotos::GotoResolver;
use crate::utils::setup_tracing::setup_tracing_with_level;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, post, web};
use log::{error, info};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::metadata::LevelFilter;

#[derive(Deserialize)]
struct SerpResolveInput {
    html: String,
    proxy_provider: Option<String>,
    cookies: HashMap<String, String>,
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
    let user = std::env::var("IPLOOP_USER").unwrap_or_else(|_| "default".to_string());
    let password = std::env::var("IPLOOP_PASSWORD").unwrap_or_else(|_| "default".to_string());

    let iploop = IpLoopProxy {
        country: Some("us".to_string()),
        state: None,
        city: None,
        session_id: None,
        user_id: user,
        password,
    };
    let proxy_connection_string = &iploop.connection_string();

    let rendered = extract_injected_html(req.html.clone());
    if let Err(e) = rendered {
        return HttpResponse::Created().json(SerpResolveOutputError {
            error: format!("{}", e).to_string(),
        });
    }
    let rendered = rendered.unwrap();

    let found_gotos = extract_basic_gotos(&rendered);
    if let Err(e) = found_gotos {
        return HttpResponse::Created().json(SerpResolveOutputError {
            error: format!("{}", e).to_string(),
        });
    }
    let found_gotos = found_gotos.unwrap();

    let mut resolved = HashMap::new();
    let goto_resolver = GotoResolver::new(iploop, req.cookies.clone());

    let mut to_await = Vec::new();
    let mut intermediate_vec = Vec::new();
    for goto_struct in &found_gotos {
        let intermediate = match &goto_struct.data_chal {
            Some(_) => unpack(&goto_struct),
            None => goto_struct.goto_link_original.clone(),
        };
        intermediate_vec.push(intermediate.clone());
        let out = goto_resolver.resolve_goto(intermediate.clone());
        to_await.push(out);
    }

    let all_out = futures::future::join_all(to_await).await;

    for (i, goto_struct) in found_gotos.iter().enumerate() {
        let intermediate = intermediate_vec[i].clone();
        let out = &all_out[i];
        match out {
            Ok(val) => {
                info!("found: {} {}", val.0.clone(), val.1.clone());
                resolved.insert(goto_struct.goto_link_original.clone(), val.0.clone());
            }
            Err(e) => {
                error!("error: {e} from {intermediate}");
                resolved.insert(
                    goto_struct.goto_link_original.clone(),
                    "unable to resolve".to_string(),
                );
            }
        }
    }

    HttpResponse::Created().json(SerpResolveOutput {
        html: "".to_string(),
        proxy: proxy_connection_string.clone(),
        resolved,
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    setup_tracing_with_level(LevelFilter::INFO);

    HttpServer::new(|| App::new().service(resolve))
        .bind(("0.0.0.0", 8337))?
        .run()
        .await
}
