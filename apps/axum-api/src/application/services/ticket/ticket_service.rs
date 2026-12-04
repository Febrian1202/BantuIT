use chrono::Utc;
use serde_json::{Map, Value::Object, json, to_value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::{
        dtos::{
            CreateTicketRequest, TicketAssetInfo, TicketCategoryInfo, TicketDepartmentInfo,
            TicketPriorityInfo, TicketReporterInfo, TicketResponse, TicketStatusInfo,
            TicketTechnicianInfo, UpdateTicketRequest,
        },
        services::{
            audit::{AuditEntry, AuditLogger},
            sla::SlaService,
        },
    },
    common::AppError,
    domain::{
        authorization::resolve_ticket_actors,
        enums::{
            AssetStatus::{Lost, Retired},
            AuditAction::{self, Create},
            AuditModule, RoleName,
            TicketActor::{self},
            TicketStatusName::{self, Open},
        },
        models::{
            Asset, CreateTicketRow, Department, Ticket, TicketCategory, TicketCategoryWithParent,
            TicketPriority, User,
        },
        repositories::{
            asset::{DynAssetAssignmentRepo, DynAssetRepo},
            department::DynDepartmentRepo,
            ticket::{
                DynTicketAttachmentRepo, DynTicketCategoryRepo, DynTicketCommentRepo,
                DynTicketHistoryRepo, DynTicketPriorityRepo, DynTicketRepo,
            },
            user::DynUserRepo,
        },
    },
    interface::extractors::ClientInfo,
};

#[derive(Clone)]
pub struct TicketRepo {
    ticket_repo: DynTicketRepo,
    category_repo: DynTicketCategoryRepo,
    priority_repo: DynTicketPriorityRepo,
    attachment_repo: DynTicketAttachmentRepo,
    comment_repo: DynTicketCommentRepo,
    history_repo: DynTicketHistoryRepo,
}

impl TicketRepo {
    pub fn new(
        ticket_repo: DynTicketRepo,
        category_repo: DynTicketCategoryRepo,
        priority_repo: DynTicketPriorityRepo,
        attachment_repo: DynTicketAttachmentRepo,
        comment_repo: DynTicketCommentRepo,
        history_repo: DynTicketHistoryRepo,
    ) -> Self {
        Self {
            ticket_repo,
            category_repo,
            priority_repo,
            attachment_repo,
            comment_repo,
            history_repo,
        }
    }
}

#[derive(Clone)]
pub struct TicketService {
    ticket: TicketRepo,
    asset_repo: DynAssetRepo,
    assignment_repo: DynAssetAssignmentRepo,
    user_repo: DynUserRepo,
    department_repo: DynDepartmentRepo,
    audit_logger: AuditLogger,
    pool: PgPool,
}

impl TicketService {
    pub fn new(
        ticket: TicketRepo,
        asset_repo: DynAssetRepo,
        assignment_repo: DynAssetAssignmentRepo,
        user_repo: DynUserRepo,
        department_repo: DynDepartmentRepo,
        audit_logger: AuditLogger,
        pool: PgPool,
    ) -> Self {
        Self {
            ticket,
            asset_repo,
            assignment_repo,
            user_repo,
            department_repo,
            audit_logger,
            pool,
        }
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Ticket, AppError> {
        self.ticket.ticket_repo.find_by_id(id).await
    }

    pub async fn create_ticket(
        &self,
        data: CreateTicketRequest,
        actor: User,
        client: ClientInfo,
    ) -> Result<TicketResponse, AppError> {
        let (category, priority, asset, department) = self
            .validate_and_resolve_inputs(
                &actor.id,
                data.category_id,
                data.priority_id,
                data.asset_id,
                actor.department_id,
            )
            .await?;

        let mut tx = self.pool.begin().await?;

        let now = Utc::now();

        let next_val = self
            .ticket
            .ticket_repo
            .get_next_ticket_number(&mut tx)
            .await?;
        let ticket_number = format!("TCK-{:04}", next_val);

        let sla_deadline = SlaService::calculate_deadline(now, priority.sla_minutes);
        let sla_status =
            SlaService::resolve_sla_status(false, Some(sla_deadline), false, now).into();
        let sla_remaining_minutes =
            SlaService::remaining_minutes(Some(sla_deadline), None, None, now);

        let inserted_ticket = self
            .ticket
            .ticket_repo
            .create_ticket(
                &mut tx,
                CreateTicketRow {
                    id: Uuid::now_v7(),
                    title: data.title,
                    ticket_number,
                    description: data.description,
                    category_id: category.id,
                    priority_id: priority.id,
                    status_id: Open.id(),
                    reporter_id: actor.id,
                    department_id: actor.department_id,
                    asset_id: asset.as_ref().map(|a| a.id),
                    sla_duration_minutes: priority.sla_minutes,
                    sla_deadline: Some(sla_deadline),
                    now,
                },
            )
            .await?;

        self.ticket
            .history_repo
            .create_history(
                &mut tx,
                inserted_ticket.id,
                actor.id,
                "status_id".to_string(),
                None,
                Some(Open.label().to_string()),
            )
            .await?;

        let entry = AuditEntry {
            module_id: inserted_ticket.id.to_string(),
            description: Some(format!("Ticket #{} dibuat.", inserted_ticket.ticket_number)),
            old_data: None,
            new_data: to_value(&inserted_ticket).ok(),
        };

        self.audit_logger
            .log(
                &mut tx,
                actor.id,
                Create,
                AuditModule::Ticket,
                entry,
                client,
            )
            .await?;

        let available_actions = self.resolve_available_actions(&inserted_ticket, &actor)?;
        let editable_fields = self.resolve_editable_fields(&inserted_ticket, &actor)?;

        let response = TicketResponse {
            id: inserted_ticket.id,
            ticket_number: inserted_ticket.ticket_number,
            title: inserted_ticket.title,
            description: inserted_ticket.description,
            status: TicketStatusInfo {
                id: inserted_ticket.status_id,
                name: TicketStatusName::from_id(inserted_ticket.status_id)?
                    .label()
                    .to_string(),
            },
            asset: asset.map(|d| TicketAssetInfo {
                id: d.id,
                asset_tag: d.asset_tag,
                name: d.name,
                deleted: Some(d.deleted_at.is_some()),
            }),
            priority: TicketPriorityInfo {
                id: priority.id,
                name: priority.name,
                sla_minutes: priority.sla_minutes,
            },
            category: TicketCategoryInfo {
                id: category.id,
                name: category.name,
            },
            reporter: TicketReporterInfo {
                id: actor.id,
                full_name: actor.full_name.clone(),
                department: department.as_ref().map(|d| d.name.clone()),
            },
            department: department.map(|d| TicketDepartmentInfo {
                id: d.id,
                name: d.name,
            }),
            sla_duration_minutes: priority.sla_minutes,
            sla_deadline: Some(sla_deadline),
            sla_breached: false,
            sla_status,
            sla_remaining_minutes,
            resolved_at: None,
            technician: None,
            available_actions,
            editable_fields,
            closed_at: None,
            comments_count: 0,
            attachments_count: 0,
            created_at: inserted_ticket.created_at,
            updated_at: inserted_ticket.updated_at,
        };

        tx.commit().await?;
        Ok(response)
    }

    pub async fn show_ticket(
        &self,
        ticket: Ticket,
        actor: User,
    ) -> Result<TicketResponse, AppError> {
        let (
            category,
            priority,
            asset,
            department,
            reporter,
            technician,
            attachments_count,
            comments_count,
        ) = self.resolve_relations(&ticket).await?;

        let now = Utc::now();
        let status = TicketStatusName::from_id(ticket.status_id)?;

        let sla_status = SlaService::resolve_sla_status(
            ticket.sla_breached,
            ticket.sla_deadline,
            status.is_closed(),
            now,
        );

        let sla_remaining_minutes = SlaService::remaining_minutes(
            ticket.sla_deadline,
            ticket.resolved_at,
            ticket.closed_at,
            now,
        );

        let available_actions = self.resolve_available_actions(&ticket, &actor)?;
        let editable_fields = self.resolve_editable_fields(&ticket, &actor)?;

        let response = TicketResponse {
            id: ticket.id,
            ticket_number: ticket.ticket_number,
            department: department.as_ref().map(|d| TicketDepartmentInfo {
                id: d.id,
                name: d.name.clone(),
            }),
            asset: asset.map(|a| TicketAssetInfo {
                id: a.id,
                asset_tag: a.asset_tag,
                name: a.name,
                deleted: if a.deleted_at.is_some() {
                    Some(true)
                } else {
                    None
                },
            }),
            priority: TicketPriorityInfo {
                id: priority.id,
                name: priority.name,
                sla_minutes: priority.sla_minutes,
            },
            category: TicketCategoryInfo {
                id: category.id,
                name: category.name,
            },
            title: ticket.title,
            status: TicketStatusInfo {
                id: ticket.status_id,
                name: TicketStatusName::from_id(ticket.status_id)?
                    .label()
                    .to_string(),
            },
            reporter: TicketReporterInfo {
                id: reporter.id,
                full_name: reporter.full_name,
                department: department.map(|d| d.name),
            },
            attachments_count,
            available_actions,
            closed_at: ticket.closed_at,
            comments_count,
            description: ticket.description,
            technician: technician.map(|t| TicketTechnicianInfo {
                id: t.id,
                full_name: t.full_name,
            }),
            sla_duration_minutes: ticket.sla_duration_minutes,
            sla_deadline: ticket.sla_deadline,
            sla_breached: ticket.sla_breached,
            sla_status: sla_status.into(),
            sla_remaining_minutes,
            editable_fields,
            resolved_at: ticket.resolved_at,
            created_at: ticket.created_at,
            updated_at: ticket.updated_at,
        };

        Ok(response)
    }

    pub async fn update_ticket(
        &self,
        data: UpdateTicketRequest,
        ticket: Ticket,
        actor: User,
        client: ClientInfo,
    ) -> Result<TicketResponse, AppError> {
        if TicketStatusName::from_id(ticket.status_id)?.is_final() {
            return Err(AppError::ConflictTicketFinal);
        }

        let can_edit_category = actor.role_name.is_admin()
            || actor
                .role_name
                .has_role(&[RoleName::Manager, RoleName::Technician]);

        let mut new_category_name: Option<String> = None;
        if let Some(cat_id) = data.category_id {
            let cat = self
                .ticket
                .category_repo
                .find_category_by_id(cat_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error("category_id", "Kategori yang dipilih tidak valid.")
                })?;

            if can_edit_category {
                new_category_name = Some(cat.name);
            }
        }

        let old_category_name = self
            .ticket
            .category_repo
            .get_category_by_id(ticket.category_id)
            .await?
            .name;

        let new_title = data.title.clone().unwrap_or_else(|| ticket.title.clone());
        let new_description = data
            .description
            .clone()
            .unwrap_or_else(|| ticket.description.clone());

        let new_category_id = if can_edit_category {
            data.category_id.unwrap_or(ticket.category_id)
        } else {
            ticket.category_id
        };

        // Begin transaction
        let mut tx = self.pool.begin().await?;

        // Updating ticket
        let updated_ticket = self
            .ticket
            .ticket_repo
            .update_ticket_by_id(
                &mut tx,
                ticket.id,
                new_title.clone(),
                new_description.clone(),
                new_category_id,
            )
            .await?;

        // Catat perubahan ticket ke ticket_history
        if new_title != ticket.title {
            self.ticket
                .history_repo
                .create_history(
                    &mut tx,
                    ticket.id,
                    actor.id,
                    "title".into(),
                    Some(ticket.title.clone()),
                    Some(new_title),
                )
                .await?;
        }

        if new_description != ticket.description {
            self.ticket
                .history_repo
                .create_history(
                    &mut tx,
                    ticket.id,
                    actor.id,
                    "description".into(),
                    Some(ticket.description.clone()),
                    Some(new_description),
                )
                .await?;
        }

        if new_category_id != ticket.category_id {
            self.ticket
                .history_repo
                .create_history(
                    &mut tx,
                    ticket.id,
                    actor.id,
                    "category_id".into(),
                    Some(old_category_name),
                    new_category_name,
                )
                .await?;
        }

        // Catat aksi ke audit_logger
        let mut old_map = Map::new();
        let mut new_map = Map::new();

        if let Some(ref title) = data.title {
            old_map.insert("title".into(), json!(ticket.title));
            new_map.insert("title".into(), json!(title));
        }

        if let Some(ref desc) = data.description {
            old_map.insert("description".into(), json!(ticket.description));
            new_map.insert("description".into(), json!(desc));
        }

        if can_edit_category && data.category_id.is_some() {
            old_map.insert("category_id".into(), json!(ticket.category_id));
            new_map.insert("category_id".into(), json!(data.category_id));
        }

        let entry = AuditEntry {
            module_id: ticket.id.to_string(),
            description: Some(format!(
                "Ticket #{} diperbarui.",
                updated_ticket.ticket_number
            )),
            old_data: Some(Object(old_map)),
            new_data: Some(Object(new_map)),
        };

        self.audit_logger
            .log(
                &mut tx,
                actor.id,
                AuditAction::Update,
                AuditModule::Ticket,
                entry,
                client,
            )
            .await?;

        // Commit transaction
        tx.commit().await?;

        let response = self.show_ticket(updated_ticket, actor).await?;

        Ok(response)
    }

    pub async fn delete_ticket(
        &self,
        ticket: Ticket,
        actor: User,
        client: ClientInfo,
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        self.ticket
            .ticket_repo
            .soft_delete_by_id(&mut tx, ticket.id)
            .await?;

        let entry = AuditEntry {
            module_id: ticket.id.to_string(),
            description: Some(format!("Ticket #{} dihapus.", ticket.ticket_number)),
            old_data: None,
            new_data: None,
        };

        self.audit_logger
            .log(
                &mut tx,
                actor.id,
                AuditAction::Delete,
                AuditModule::Ticket,
                entry,
                client,
            )
            .await?;

        tx.commit().await?;
        Ok(())
    }

    async fn resolve_relations(
        &self,
        ticket: &Ticket,
    ) -> Result<
        (
            TicketCategoryWithParent,
            TicketPriority,
            Option<Asset>,
            Option<Department>,
            User,
            Option<User>,
            i64,
            i64,
        ),
        AppError,
    > {
        let category_fut = async {
            let category = self
                .ticket
                .category_repo
                .get_category_by_id(ticket.category_id)
                .await?;
            Ok(category)
        };

        let priority_fut = async {
            let priority = self
                .ticket
                .priority_repo
                .get_priority_by_id(ticket.priority_id)
                .await?;
            Ok(priority)
        };

        let asset_fut = async {
            let Some(id) = ticket.asset_id else {
                return Ok(None);
            };

            let asset = self.asset_repo.get_asset_by_id_with_trashed(id).await?;
            Ok(Some(asset))
        };

        let department_fut = async {
            let Some(id) = ticket.department_id else {
                return Ok(None);
            };

            let department = self.department_repo.get_department_by_id(id).await?;

            Ok(Some(department))
        };

        let reporter_fut = async {
            let reporter = self.user_repo.get_user_by_id(ticket.reporter_id).await?;

            Ok(reporter)
        };

        let technician_fut = async {
            let Some(technician_id) = ticket.technician_id else {
                return Ok(None);
            };
            let technician = self.user_repo.get_user_by_id(technician_id).await?;
            Ok(Some(technician))
        };

        let attachments_count_fut = async {
            let count = self
                .ticket
                .attachment_repo
                .count_attachment_by_ticket_id(&ticket.id)
                .await?;
            Ok(count)
        };

        let comments_count_fut = async {
            let count = self
                .ticket
                .comment_repo
                .count_comment_by_ticket_id(&ticket.id)
                .await?;
            Ok(count)
        };

        tokio::try_join!(
            category_fut,
            priority_fut,
            asset_fut,
            department_fut,
            reporter_fut,
            technician_fut,
            attachments_count_fut,
            comments_count_fut
        )
    }

    async fn validate_and_resolve_inputs(
        &self,
        user_id: &Uuid,
        category_id: i32,
        priority_id: i32,
        asset_id: Option<Uuid>,
        department_id: Option<i32>,
    ) -> Result<
        (
            TicketCategory,
            TicketPriority,
            Option<Asset>,
            Option<Department>,
        ),
        AppError,
    > {
        let category_fut = async {
            let category = self
                .ticket
                .category_repo
                .find_category_by_id(category_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error("category_id", "Kategori yang dipilih tidak valid.")
                })?;
            Ok(category)
        };

        let priority_fut = async {
            let priority = self
                .ticket
                .priority_repo
                .find_priority_by_id(priority_id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_error("priority_id", "Prioritas yang dipilih tidak valid.")
                })?;
            Ok(priority)
        };

        let asset_fut = async {
            let Some(id) = asset_id else {
                return Ok(None);
            };

            let asset = self.asset_repo.find_asset_by_id(id).await?.ok_or_else(|| {
                AppError::validation_error("asset_id", "Asset yang dipilih tidak valid.")
            })?;

            if matches!(asset.status, Retired | Lost) {
                return Err(AppError::validation_error(
                    "asset_id",
                    "Asset yang dipilih sudah tidak aktif.",
                ));
            }

            if !self
                .assignment_repo
                .is_asset_belongs_to_user(user_id, &id)
                .await?
            {
                return Err(AppError::validation_error(
                    "asset_id",
                    "Asset yang dipilih tidak sedang ter-assign kepada Anda.",
                ));
            }

            Ok(Some(asset))
        };

        let department_fut = async {
            let Some(id) = department_id else {
                return Ok(None);
            };

            Ok(self.department_repo.get_department_by_id(id).await.ok())
        };

        tokio::try_join!(category_fut, priority_fut, asset_fut, department_fut)
    }

    fn resolve_available_actions(
        &self,
        ticket: &Ticket,
        actor: &User,
    ) -> Result<Vec<String>, AppError> {
        let status = TicketStatusName::from_id(ticket.status_id)?;
        if status.is_final() {
            return Ok(vec![]);
        }

        let actors = resolve_ticket_actors(ticket, actor);
        if actors.is_empty() {
            return Ok(vec![]);
        }

        let is_admin_or_manager =
            actors.contains(&TicketActor::Admin) || actors.contains(&TicketActor::Manager);
        let is_tech_holder = actors.contains(&TicketActor::Technician);
        let is_other_tech = actors.contains(&TicketActor::AnyTechnician) && !is_tech_holder;
        let is_reporter = actors.contains(&TicketActor::Reporter);

        let actions = match status {
            TicketStatusName::Open => {
                if is_admin_or_manager {
                    vec![
                        "assign",
                        "cancel",
                        "change_priority",
                        "comment",
                        "attach",
                        "edit",
                    ]
                } else if is_other_tech {
                    vec!["start"]
                } else if is_reporter {
                    vec!["comment", "attach", "edit"]
                } else {
                    vec![]
                }
            }
            TicketStatusName::Assigned => {
                if is_admin_or_manager {
                    vec![
                        "assign",
                        "unassign",
                        "cancel",
                        "change_priority",
                        "comment",
                        "attach",
                        "edit",
                    ]
                } else if is_tech_holder {
                    vec!["start", "change_priority", "comment", "attach", "edit"]
                } else if is_reporter {
                    vec!["comment", "attach", "edit"]
                } else {
                    vec![]
                }
            }
            TicketStatusName::InProgress => {
                if is_admin_or_manager {
                    vec![
                        "assign",
                        "cancel",
                        "change_priority",
                        "comment",
                        "attach",
                        "edit",
                    ]
                } else if is_tech_holder {
                    vec!["resolve", "change_priority", "comment", "attach", "edit"]
                } else if is_reporter {
                    vec!["comment", "attach", "edit"]
                } else {
                    vec![]
                }
            }
            TicketStatusName::Resolved => {
                if is_admin_or_manager {
                    vec!["close", "reopen", "comment", "attach", "edit"]
                } else if is_tech_holder {
                    vec!["reopen", "comment", "attach", "edit"]
                } else if is_reporter {
                    vec!["close", "reopen", "comment", "attach", "edit"]
                } else {
                    vec![]
                }
            }
            TicketStatusName::Closed => vec![],
        };

        Ok(actions.into_iter().map(String::from).collect())
    }

    fn resolve_editable_fields(
        &self,
        ticket: &Ticket,
        user: &User,
    ) -> Result<Vec<String>, AppError> {
        let status = TicketStatusName::from_id(ticket.status_id)?;
        if status.is_final() {
            return Ok(vec![]);
        }

        if user.role_name.is_admin()
            || user.role_name.is_manager()
            || user.role_name.is_technician()
        {
            Ok(vec![
                "title".into(),
                "description".into(),
                "category_id".into(),
            ])
        } else if ticket.reporter_id == user.id {
            Ok(vec!["title".into(), "description".into()])
        } else {
            Ok(vec![])
        }
    }
}
