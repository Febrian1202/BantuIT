use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::common::AppError;

#[async_trait]
pub trait TicketAttachmentRepo: Send + Sync {
    async fn count_attachment_by_ticket_id(&self, ticket_id: &Uuid) -> Result<i64, AppError>;
}

pub type DynTicketAttachmentRepo = Arc<dyn TicketAttachmentRepo>;
