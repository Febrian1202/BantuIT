use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{common::AppError, domain::repositories::ticket::TicketAttachmentRepo};

pub struct TicketAttachmentRepository {
    pool: PgPool,
}

impl TicketAttachmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TicketAttachmentRepo for TicketAttachmentRepository {
    async fn count_attachment_by_ticket_id(&self, ticket_id: &Uuid) -> Result<i64, AppError> {
        let count = sqlx::query_file_scalar!(
            "./src/sql/ticket/attachment/count_attachment_by_ticket_id.sql",
            ticket_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }
}
