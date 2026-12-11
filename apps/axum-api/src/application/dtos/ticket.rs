use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::{
    common::{deserialize_present, empty_string_as_none, validate_prohibited},
    domain::models::{TicketCategoryWithParent, TicketPriority},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParentCategoryResponse {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketCategoryResponse {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<i32>,
    pub parent: Option<ParentCategoryResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TicketCategoryWithParent> for TicketCategoryResponse {
    fn from(model: TicketCategoryWithParent) -> Self {
        Self {
            id: model.id,
            name: model.name,
            description: model.description,
            parent_id: model.parent_id,
            parent: model.parent.map(|json_parent| {
                let p = json_parent.0;
                ParentCategoryResponse {
                    id: p.id,
                    name: p.name,
                    description: p.description,
                    parent_id: p.parent_id,
                    created_at: p.created_at,
                    updated_at: p.updated_at,
                }
            }),
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTicketCategoryRequest {
    #[validate(custom(function = "validate_name_category"))]
    pub name: String,

    #[validate(length(max = 500, message = "Deskripsi tidak boleh lebih dari 500 karakter."))]
    pub description: Option<String>,

    pub parent_id: Option<i32>,
}

fn validate_name_category(name: &str) -> Result<(), ValidationError> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        let mut err = ValidationError::new("name");
        err.message = Some("Nama kategori wajib diisi.".into());
        return Err(err);
    }

    if trimmed.chars().count() > 100 {
        let mut err = ValidationError::new("name");
        err.message = Some("Nama kategori tidak boleh lebih dari 100 karakter.".into());
        return Err(err);
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTicketCategoryRequest {
    #[validate(custom(function = "validate_name_category"))]
    pub name: String,

    #[validate(length(max = 500, message = "Deskripsi tidak boleh lebih dari 500 karakter."))]
    pub description: Option<String>,

    pub parent_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTicketCategoryResponse;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketPriorityResponse {
    pub id: i32,
    pub name: String,
    pub level: Option<i32>,
    pub sla_minutes: i32,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TicketPriority> for TicketPriorityResponse {
    fn from(v: TicketPriority) -> Self {
        Self {
            id: v.id,
            name: v.name,
            level: v.level,
            sla_minutes: v.sla_minutes,
            description: v.description,
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTicketPriorityRequest {
    #[validate(custom(function = "validate_name_priority"))]
    pub name: String,

    #[validate(range(min = 1, message = "Level prioritas wajib diisi."))]
    pub level: i32,

    #[validate(range(min = 1, message = "Durasi SLA (menit) wajib diisi."))]
    pub sla_minutes: i32,

    #[validate(length(max = 500, message = "Deskripsi tidak boleh lebih dari 500 karakter."))]
    pub description: Option<String>,
}

fn validate_name_priority(name: &str) -> Result<(), ValidationError> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        let mut err = ValidationError::new("name");
        err.message = Some("Nama prioritas tiket wajib diisi.".into());
        return Err(err);
    }

    if trimmed.chars().count() > 50 {
        let mut err = ValidationError::new("name");
        err.message = Some("Nama prioritas tidak boleh lebih dari 50 karakter.".into());
        return Err(err);
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTicketPriorityRequest {
    #[validate(custom(function = "validate_name_priority"))]
    pub name: String,

    #[validate(range(min = 1, message = "Level prioritas wajib diisi."))]
    pub level: i32,

    #[validate(range(min = 1, message = "Durasi SLA minimmal 1 menit."))]
    pub sla_minutes: i32,

    #[validate(length(max = 500, message = "Deskripsi tidak boleh lebih dari 500 karakter."))]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTicketPriorityResponse;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketResponse {
    pub id: Uuid,
    pub ticket_number: String,
    pub title: String,
    pub description: String,

    // Relasi nested
    pub status: TicketStatusInfo,
    pub priority: TicketPriorityInfo,
    pub category: TicketCategoryInfo,
    pub reporter: TicketReporterInfo,
    pub technician: Option<TicketTechnicianInfo>,
    pub department: Option<TicketDepartmentInfo>,
    pub asset: Option<TicketAssetInfo>,

    // Snapshot SLA & Metrik
    pub sla_duration_minutes: i32,
    pub sla_deadline: Option<DateTime<Utc>>,
    pub sla_breached: bool,
    pub sla_status: String,
    pub sla_remaining_minutes: Option<i64>,

    // Waktu penyelesaian
    pub resolved_at: Option<DateTime<Utc>>,
    pub closed_at: Option<DateTime<Utc>>,

    // Interaksi
    pub comments_count: i64,
    pub attachments_count: i64,

    // Ability dinamis
    pub available_actions: Vec<String>,
    pub editable_fields: Vec<String>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketStatusInfo {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketPriorityInfo {
    pub id: i32,
    pub name: String,
    pub sla_minutes: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketCategoryInfo {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketReporterInfo {
    pub id: Uuid,
    pub full_name: String,
    pub department: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketListReporterInfo {
    pub id: Uuid,
    pub full_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketTechnicianInfo {
    pub id: Uuid,
    pub full_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketDepartmentInfo {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketAssetInfo {
    pub id: Uuid,
    pub asset_tag: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTicketRequest {
    #[validate(custom(function = "validate_title_ticket"))]
    pub title: String,
    #[validate(custom(function = "validate_desc_ticket"))]
    pub description: String,
    pub category_id: i32,
    pub priority_id: i32,
    pub asset_id: Option<Uuid>,
}

fn validate_title_ticket(title: &str) -> Result<(), ValidationError> {
    let trimmed = title.trim();

    if trimmed.is_empty() {
        let mut err = ValidationError::new("name");
        err.message = Some("Judul tiket wajib diisi.".into());
        return Err(err);
    }

    if trimmed.chars().count() > 200 {
        let mut err = ValidationError::new("name");
        err.message = Some("Judul tiket tidak boleh lebih dari 200 karakter.".into());
        return Err(err);
    }

    Ok(())
}

fn validate_desc_ticket(desc: &str) -> Result<(), ValidationError> {
    let trimmed = desc.trim();

    if trimmed.is_empty() {
        let mut err = ValidationError::new("description");
        err.message = Some("Deskripsi wajib diisi.".into());
        return Err(err);
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTicketRequest {
    #[validate(custom(function = "validate_title_ticket"))]
    pub title: Option<String>,

    #[validate(custom(function = "validate_desc_ticket"))]
    pub description: Option<String>,
    pub category_id: Option<i32>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Status tiket tidak dapat diubah lewat update umum."
    ))]
    pub status_id: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Teknisi tiket tidak dapat diubah lewat update umum."
    ))]
    pub technician_id: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Pelapor tiket tidak dapat diubah."
    ))]
    pub reporter_id: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Nomor tiket tidak dapat diubah."
    ))]
    pub ticket_number: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Durasi SLA tidak dapat diubah."
    ))]
    pub sla_duration_minutes: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Batas waktu SLA tidak dapat diubah."
    ))]
    pub sla_deadline: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Status SLA tidak dapat diubah."
    ))]
    pub sla_breached: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Waktu Breach SLA tidak dapat diubah."
    ))]
    pub sla_breached_at: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Waktu resolusi tidak dapat diubah."
    ))]
    pub resolved_at: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Waktu penutupan tidak dapat diubah."
    ))]
    pub closed_at: Option<Value>,

    #[serde(default, deserialize_with = "deserialize_present")]
    #[validate(custom(
        function = "validate_prohibited",
        message = "Departemen tidak dapat diubah."
    ))]
    pub department_id: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTicketResponse;

fn validate_comma_ids(val: &str) -> Result<(), ValidationError> {
    let valid = !val.is_empty()
        && val
            .split(',')
            .all(|part| part.parse::<i32>().is_ok_and(|id| id > 0));
    if valid {
        Ok(())
    } else {
        Err(ValidationError::new("comma_ids"))
    }
}

fn validate_technician_filter(val: &str) -> Result<(), ValidationError> {
    if val == "unassigned" || Uuid::parse_str(val).is_ok() {
        Ok(())
    } else {
        Err(ValidationError::new("technician_id"))
    }
}

fn validate_uuid_filter(val: &str) -> Result<(), ValidationError> {
    if Uuid::parse_str(val).is_ok() {
        Ok(())
    } else {
        Err(ValidationError::new("uuid"))
    }
}

fn validate_positive_int(val: &str) -> Result<(), ValidationError> {
    if val.parse::<i32>().is_ok_and(|n| n > 0) {
        Ok(())
    } else {
        Err(ValidationError::new("integer"))
    }
}

fn validate_sla_status(val: &str) -> Result<(), ValidationError> {
    if matches!(val, "on_track" | "breached") {
        Ok(())
    } else {
        Err(ValidationError::new("sla_status"))
    }
}

fn validate_ymd_date(val: &str) -> Result<(), ValidationError> {
    if NaiveDate::parse_from_str(val, "%Y-%m-%d").is_ok() {
        Ok(())
    } else {
        Err(ValidationError::new("date_format"))
    }
}

fn validate_sort_by(val: &str) -> Result<(), ValidationError> {
    if matches!(
        val,
        "created_at"
            | "updated_at"
            | "sla_deadline"
            | "priority_id"
            | "status_id"
            | "ticket_number"
    ) {
        Ok(())
    } else {
        Err(ValidationError::new("sort_by"))
    }
}

fn validate_sort_dir(val: &str) -> Result<(), ValidationError> {
    if matches!(val, "asc" | "desc") {
        Ok(())
    } else {
        Err(ValidationError::new("sort_dir"))
    }
}

fn validate_min_one(val: &str) -> Result<(), ValidationError> {
    match val.parse::<i64>() {
        Ok(n) if n >= 1 => Ok(()),
        Ok(_) => {
            let mut err = ValidationError::new("min");
            err.message = Some("Halaman minimal 1.".into());
            Err(err)
        }
        Err(_) => {
            let mut err = ValidationError::new("integer");
            err.message = Some("Halaman harus berupa angka.".into());
            Err(err)
        }
    }
}

fn validate_per_page(val: &str) -> Result<(), ValidationError> {
    match val.parse::<i64>() {
        Ok(n) if n >= 1 => Ok(()),
        Ok(_) => {
            let mut err = ValidationError::new("min");
            err.message = Some("Per halaman minimal 1.".into());
            Err(err)
        }
        Err(_) => {
            let mut err = ValidationError::new("integer");
            err.message = Some("Per halaman harus berupa angka.".into());
            Err(err)
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Validate)]
pub struct IndexTicketQuery {
    #[serde(default, deserialize_with = "empty_string_as_none")]
    pub search: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_comma_ids",
        message = "Filter status tidak valid."
    ))]
    pub status_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_comma_ids",
        message = "Filter prioritas tidak valid."
    ))]
    pub priority_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_comma_ids",
        message = "Filter kategori tidak valid."
    ))]
    pub category_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_technician_filter",
        message = "Filter teknisi tidak valid."
    ))]
    pub technician_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_uuid_filter",
        message = "Filter pelapor tidak valid."
    ))]
    pub reporter_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_positive_int",
        message = "Filter departemen tidak valid."
    ))]
    pub department_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_uuid_filter",
        message = "Filter aset tidak valid."
    ))]
    pub asset_id: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_sla_status", message = "Filter SLA tidak valid."))]
    pub sla_status: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_ymd_date", message = "Tanggal awal tidak valid."))]
    pub created_from: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_ymd_date", message = "Tanggal akhir tidak valid."))]
    pub created_to: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_sort_by", message = "Kolom sort_by tidak valid."))]
    pub sort_by: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(
        function = "validate_sort_dir",
        message = "Arah pengurutan tidak valid."
    ))]
    pub sort_dir: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_min_one"))]
    pub page: Option<String>,

    #[serde(default, deserialize_with = "empty_string_as_none")]
    #[validate(custom(function = "validate_per_page"))]
    pub per_page: Option<String>,
}

impl IndexTicketQuery {
    pub fn parse_ids(raw: &Option<String>) -> Vec<i32> {
        raw.as_deref()
            .map(|s| s.split(',').filter_map(|p| p.parse::<i32>().ok()).collect())
            .unwrap_or_default()
    }

    pub fn page_or_default(&self) -> i64 {
        self.page
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(1)
            .max(1)
    }

    pub fn per_page_clamped(&self) -> i64 {
        self.per_page
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(10)
            .clamp(1, 100)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketListItemResponse {
    pub id: Uuid,
    pub ticket_number: String,
    pub title: String,

    pub status: TicketStatusInfo,
    pub priority: TicketPriorityInfo,
    pub category: TicketCategoryInfo,
    pub reporter: TicketListReporterInfo,
    pub technician: Option<TicketTechnicianInfo>,

    pub sla_deadline: Option<DateTime<Utc>>,
    pub sla_breached: bool,
    pub sla_status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TicketStatusRequest {
    pub status_id: i32,
    #[validate(length(max = 2000, message = "Catatan tidak boleh lebih dari 2000 karakter"))]
    pub note: Option<String>,
    pub expected_status_id: Option<i32>,
}
