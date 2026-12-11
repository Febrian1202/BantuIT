use std::sync::Arc;

use async_trait::async_trait;

use crate::{common::AppError, domain::models::TicketStatus};

#[async_trait]
pub trait TicketStatusRepo: Send + Sync {
    async fn get_by_id(&self, id: i32) -> Result<TicketStatus, AppError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<TicketStatus>, AppError>;
}

pub type DynTicketStatusRepo = Arc<dyn TicketStatusRepo>;
