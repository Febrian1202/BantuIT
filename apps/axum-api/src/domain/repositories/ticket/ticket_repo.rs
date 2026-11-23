use std::sync::Arc;

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::models::{Ticket, ticket::CreateTicketRow},
};
use async_trait::async_trait;

#[async_trait]
pub trait TicketRepo: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Ticket, AppError>;
    async fn create_ticket(
        &self,
        conn: &mut PgConnection,
        data: CreateTicketRow,
    ) -> Result<Ticket, AppError>;
    async fn get_next_ticket_number(&self, conn: &mut PgConnection) -> Result<i64, AppError>;
}

pub type DynTicketRepo = Arc<dyn TicketRepo>;
