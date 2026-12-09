use std::sync::Arc;

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::AppError,
    domain::models::{
        Ticket,
        ticket::{CreateTicketRow, TicketFilter, TicketListRow},
    },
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
    async fn update_ticket_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
        title: String,
        description: String,
        category_id: i32,
    ) -> Result<Ticket, AppError>;
    async fn soft_delete_by_id(
        &self,
        conn: &mut PgConnection,
        ticket_id: Uuid,
    ) -> Result<(), AppError>;
    async fn paginate_tickets(
        &self,
        filter: &TicketFilter,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<TicketListRow>, i64), AppError>;
}

pub type DynTicketRepo = Arc<dyn TicketRepo>;
