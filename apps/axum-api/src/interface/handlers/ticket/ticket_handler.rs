use axum::extract::State;

use crate::{
    application::dtos::{CreateTicketRequest, TicketResponse},
    common::{ApiResponse, ApiResult},
    domain::{authorization::gate::Gate, enums::Ability::TicketCreate},
    interface::{
        AppState,
        extractors::{AuthUser, ClientInfo, ValidatedJson},
    },
};

pub async fn create_ticket(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    client: ClientInfo,
    ValidatedJson(payload): ValidatedJson<CreateTicketRequest>,
) -> ApiResult<TicketResponse> {
    Gate::check(&user, TicketCreate)?;
    let response = state
        .ticket_service
        .create_ticket(payload, user, client)
        .await?;
    Ok(ApiResponse::created(
        response,
        "Ticket created successfully.",
    ))
}
