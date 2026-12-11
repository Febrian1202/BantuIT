use async_trait::async_trait;
use sqlx::{PgPool, query_file_as};

use crate::{
    common::AppError,
    domain::{
        enums::TicketStatusName, models::TicketStatus, repositories::ticket::TicketStatusRepo,
    },
};

pub struct TicketStatusRepository {
    pool: PgPool,
}

impl TicketStatusRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TicketStatusRepo for TicketStatusRepository {
    async fn get_by_id(&self, id: i32) -> Result<TicketStatus, AppError> {
        let status = query_file_as!(
            TicketStatus,
            "./src/sql/ticket/status/get_status_by_id.sql",
            id
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(status)
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<TicketStatus>, AppError> {
        Ok(sqlx::query_file_as!(
            TicketStatus,
            "./src/sql/ticket/status/find_status_by_id.sql",
            id
        )
        .fetch_optional(&self.pool)
        .await?)
    }
}
