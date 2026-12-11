use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{common::AppError, domain::models::TicketComment};

#[async_trait]
pub trait TicketCommentRepo: Send + Sync {
    async fn count_comment_by_ticket_id(&self, ticket_id: &Uuid) -> Result<i64, AppError>;
    async fn create_comment(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        actor_id: Uuid,
        body: String,
    ) -> Result<TicketComment, AppError>;
}

pub type DynTicketCommentRepo = Arc<dyn TicketCommentRepo>;
