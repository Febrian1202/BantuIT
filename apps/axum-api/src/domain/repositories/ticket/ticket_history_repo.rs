use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{common::AppError, domain::models::TicketHistory};

#[async_trait]
pub trait TicketHistoryRepo: Send + Sync {
    async fn create_history(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        user_id: Uuid,
        field_changed: String,
        old_value: Option<String>,
        new_value: Option<String>,
    ) -> Result<TicketHistory, AppError>;
    async fn find_history_by_id(&self, id: Uuid) -> Result<Option<TicketHistory>, AppError>;
}

pub type DynTicketHistoryRepo = Arc<dyn TicketHistoryRepo>;
