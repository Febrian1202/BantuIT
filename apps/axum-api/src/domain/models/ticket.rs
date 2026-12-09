use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::enums::TechnicianFilter;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Ticket {
    pub id: Uuid,
    pub ticket_number: String,
    pub title: String,
    pub description: String,
    pub category_id: i32,
    pub priority_id: i32,
    pub status_id: i32,
    pub reporter_id: Uuid,
    pub technician_id: Option<Uuid>,
    pub department_id: Option<i32>,
    pub asset_id: Option<Uuid>,
    pub sla_duration_minutes: i32,
    pub sla_deadline: Option<DateTime<Utc>>,
    pub sla_breached: bool,
    pub sla_breached_at: Option<DateTime<Utc>>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TicketListRow {
    pub id: Uuid,
    pub ticket_number: String,
    pub title: String,

    // Status
    pub status_id: i32,
    pub status_name: String,
    pub status_is_closed: bool,

    // Priority
    pub priority_id: i32,
    pub priority_name: String,
    pub priority_sla_minutes: i32,

    // Category
    pub category_id: i32,
    pub category_name: String,

    // Reporter
    pub reporter_id: Uuid,
    pub reporter_full_name: String,

    // Technician
    pub technician_id: Option<Uuid>,
    pub technician_full_name: Option<String>,

    // SLA & Timestamps
    pub sla_deadline: Option<DateTime<Utc>>,
    pub sla_breached: bool,
    pub created_at: DateTime<Utc>,
}

pub struct TicketFilter {
    pub search: Option<String>,
    pub status_ids: Vec<i32>,
    pub priority_ids: Vec<i32>,
    pub category_ids: Vec<i32>,
    pub technician: Option<TechnicianFilter>,
    pub reporter_id: Option<Uuid>,
    pub department_id: Option<i32>,
    pub asset_id: Option<Uuid>,
    pub sla_status: Option<String>,
    pub created_from: Option<DateTime<Utc>>,
    pub created_to: Option<DateTime<Utc>>,
    pub sort_by: String,
    pub sort_dir: String,
}

pub struct CreateTicketRow {
    pub id: Uuid,
    pub title: String,
    pub ticket_number: String,
    pub description: String,
    pub category_id: i32,
    pub priority_id: i32,
    pub status_id: i32,
    pub reporter_id: Uuid,
    pub department_id: Option<i32>,
    pub asset_id: Option<Uuid>,
    pub sla_duration_minutes: i32,
    pub sla_deadline: Option<DateTime<Utc>>,
    pub now: DateTime<Utc>,
}
