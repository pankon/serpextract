use std::sync::Arc;
use tokio::sync::Mutex;
use crate::atoms::serp_state::SerpState;
use crate::engine::userbrowser::UserBrowser;
use crate::engine::userbrowser_pool_trait::UserBrowserPoolTrait;

#[derive(Clone)]
pub struct SerpManager {
    user_browser_pool: Arc<Mutex<dyn UserBrowserPoolTrait<SerpState> + Send>>,
}

impl SerpManager {
    pub fn new(
        user_browser_pool: Arc<Mutex<dyn UserBrowserPoolTrait<SerpState> + Send>>,
    ) -> Self {
        Self {
            user_browser_pool,
        }
    }

    pub async fn init(&mut self) {
        let mut ub_pool = Arc::get_mut(&mut self.user_browser_pool).unwrap().get_mut();

        ub_pool.create().await.unwrap();

        for ub in ub_pool.vec().await.unwrap() {
            // ub.state.tester_id = self.tester_id.clone();
            // ub.state.root_url = self.root_url.clone();
        }

        ub_pool.init().await.unwrap();
    }

    pub async fn maintain(&mut self) {
        Arc::get_mut(&mut self.user_browser_pool)
            .unwrap()
            .get_mut()
            .maintain()
            .await
            .unwrap();
    }

    pub fn use_ub(&mut self) -> Option<&mut UserBrowser<SerpState>> {
        Arc::get_mut(&mut self.user_browser_pool)
            .unwrap()
            .get_mut()
            .use_ub()
    }
}
