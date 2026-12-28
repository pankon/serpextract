pub mod atoms;
pub mod emulate;
mod engine;
pub mod extractor;
pub mod handlers;
pub mod proxy;
pub mod resolver;
pub mod sandbox;
pub mod utils;
pub mod vector;

use crate::emulate::serp_manager::SerpManager;
use crate::engine::userbrowser_pool::UserBrowserPool;
use crate::handlers::resolve::resolve;
use crate::proxy::iploop::IpLoopProxy;
use crate::utils::setup_tracing::setup_tracing_with_level;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, post, web};
use std::env;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tracing::metadata::LevelFilter;

struct AppState {
    value: RwLock<SerpManager>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    setup_tracing_with_level(LevelFilter::INFO);

    HttpServer::new(|| {
        let proxy_pool = IpLoopProxy {
            user_id: env::var("IPLOOP_USER").expect("PROXY_USER"),
            password: env::var("IPLOOP_PASSWORD").expect("IPLOOP_PASSWORD"),
            ..Default::default()
        };
        let user_browser_pool = UserBrowserPool::new(
            10,
            Some(5),
            Arc::new(proxy_pool),
            async |ub| Ok(()),
            async |ub| Ok(()),
        );

        let state = web::Data::new(AppState {
            value: RwLock::new(SerpManager::new(Arc::new(Mutex::new(user_browser_pool)))),
        });
        App::new().app_data(state.clone()).service(resolve)
    })
    .bind(("0.0.0.0", 8337))?
    .run()
    .await
}
