use crate::engine::userbrowser::UserBrowser;
use async_trait::async_trait;
use std::error::Error;

pub type AppError = Box<dyn Error + Send + Sync + 'static>;

#[async_trait(?Send)]
pub trait UserBrowserPoolTrait<T>
where
    T: Default + Clone,
{
    async fn create(&mut self) -> Result<(), AppError>;
    async fn vec(&mut self) -> Result<Vec<&mut UserBrowser<T>>, AppError>;
    async fn init(&mut self) -> Result<(), AppError>;
    async fn maintain(&mut self) -> Result<(), AppError>;
    fn use_ub(&mut self) -> Option<&mut UserBrowser<T>>;
}
