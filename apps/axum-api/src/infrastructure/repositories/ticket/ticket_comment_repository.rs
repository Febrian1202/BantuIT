use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{common::AppError, domain::repositories::ticket::TicketCommentRepo};

pub struct TicketCommentRepository {
    pool: PgPool,
}

impl TicketCommentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TicketCommentRepo for TicketCommentRepository {
    async fn count_comment_by_ticket_id(&self, ticket_id: &Uuid) -> Result<i64, AppError> {
        let count = sqlx::query_file_scalar!(
            "./src/sql/ticket/comment/count_comment_by_ticket_id.sql",
            ticket_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }
}
