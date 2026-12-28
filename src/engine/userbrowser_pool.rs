use crate::engine::userbrowser::UserBrowser;
use crate::engine::userbrowser_pool_trait::{AppError, UserBrowserPoolTrait};
use crate::proxy::api::ProxyPool;
use async_trait::async_trait;
use log::{error, info};
use rand::prelude::IteratorRandom;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::time;

// T is state
#[derive(Clone)]
pub struct UserBrowserPool<T, F, G>
where
    T: Default + Clone,
    F: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
    G: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
{
    pub n_in_pool: usize,
    pub max_usage_count: Option<usize>,
    pub user_browsers: HashMap<String, UserBrowser<T>>,
    pub warmup_fn: F,
    pub maintain_fn: G,
    pub proxy_pool: Arc<dyn ProxyPool>,
}

// the idea here is we allow warming/trustbuilding, and then rotate
// we store the above in a simple cache, to be replaced by a shared cache such as redis
// with a timeout

impl<T, F, G> UserBrowserPool<T, F, G>
where
    T: Default + Clone,
    F: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
    G: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
{
    pub fn new(
        n_in_pool: usize,
        max_usage_count: Option<usize>,
        proxy_pool: Arc<dyn ProxyPool>,
        warmup: F,
        maintain: G,
    ) -> Self {
        Self {
            n_in_pool,
            max_usage_count,
            user_browsers: Default::default(),
            proxy_pool,
            warmup_fn: warmup,
            maintain_fn: maintain,
        }
    }

    async fn generate_new(&self, uuid: &str) -> UserBrowser<T> {
        let proxy_provider = self.proxy_pool.get_proxy();
        UserBrowser::new(proxy_provider, uuid.to_string())
    }

    async fn retire(&mut self, uuid: &String) {
        self.user_browsers.remove(uuid);
    }
}

#[async_trait(?Send)]
impl<T, F, G> UserBrowserPoolTrait<T> for UserBrowserPool<T, F, G>
where
    T: Default + Clone,
    F: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
    G: for<'a> AsyncFn(&'a mut UserBrowser<T>) -> Result<(), AppError>,
{
    async fn create(&mut self) -> Result<(), AppError> {
        // generate new ubs
        for _ in 0..self.n_in_pool {
            let uuid = uuid::Uuid::new_v4().to_string();
            let ub = self.generate_new(&uuid).await;
            self.user_browsers.insert(uuid, ub);
        }

        Ok(())
    }

    async fn vec(&mut self) -> Result<Vec<&mut UserBrowser<T>>, AppError> {
        let mut out = Vec::new();
        for (_, ub) in &mut self.user_browsers {
            out.push(ub);
        }

        Ok(out)
    }

    async fn init(&mut self) -> Result<(), AppError> {
        // generate new ubs

        let mut resolved = HashSet::new();

        for _ in 0..10 {
            let mut unresolved = HashSet::new();
            let mut to_await_warmup = Vec::new();
            let mut uuids = Vec::new();
            for (uuid, ub) in &mut self.user_browsers {
                if resolved.contains(uuid) {
                    continue;
                }
                to_await_warmup.push((self.warmup_fn)(ub));
                uuids.push(uuid);
            }
            // if we can't afford to wait:
            /* */
            for (idx, result) in futures::future::join_all(to_await_warmup)
                .await
                .iter()
                .enumerate()
            {
                if let Err(e) = result {
                    error!("error replacing: {}", uuids[idx]);
                    unresolved.insert(uuids[idx].clone());
                } else {
                    resolved.insert(uuids[idx].clone());
                }
            }

            if unresolved.is_empty() {
                break;
            }

            info!("done with loop");
            // time::sleep(Duration::from_millis(300)).await;
        }

        Ok(())
    }

    async fn maintain(&mut self) -> Result<(), AppError> {
        let now = SystemTime::now();
        let mut to_await_warmup = Vec::new();
        let mut to_await_maintain = Vec::new();
        for (uuid, ub) in &mut self.user_browsers {
            // this hangs for some reason, fix later
            let mut do_replace = false;
            if let Some(expiry) = ub.expiry
                && expiry >= now
            {
                do_replace = true;
            }

            if let Some(max_usage_count) = self.max_usage_count
                && ub.usage_count >= max_usage_count
            {
                do_replace = true;
            }

            do_replace |= ub.is_invalid;

            if do_replace {
                info!("replacing: {uuid}");
                let proxy_provider = self.proxy_pool.get_proxy();
                *ub = UserBrowser::new(proxy_provider, uuid.clone());
                to_await_warmup.push((self.warmup_fn)(ub))
            } else {
                to_await_maintain.push((self.maintain_fn)(ub))
            }
        }

        for result in futures::future::join_all(to_await_warmup).await {
            if let Err(e) = result {
                error!("error replacing.");
            }
        }

        for result in futures::future::join_all(to_await_maintain).await {
            if let Err(e) = result {
                error!("error maintaining.");
            }
        }

        Ok(())
    }

    fn use_ub(&mut self) -> Option<&mut UserBrowser<T>> {
        // better would be to "mark" a ub as in use
        let random_idx = rand::random::<f64>() as usize % self.n_in_pool;
        let mut idx = 0;
        for (_, ub) in &mut self.user_browsers {
            if idx == random_idx {
                return Some(ub);
            }
            idx += 1;
        }

        None
    }
}
