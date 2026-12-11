use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{common::AppError, domain::models::User};

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn get_user_by_id(&self, id: Uuid) -> Result<User, AppError>;
    async fn get_active_manager(&self) -> Result<Vec<User>, AppError>;
}

pub type DynUserRepo = Arc<dyn UserRepo>;
