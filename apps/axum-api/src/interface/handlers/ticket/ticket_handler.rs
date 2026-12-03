use axum::extract::State;

use crate::{
    application::dtos::{CreateTicketRequest, TicketResponse},
    common::{ApiResponse, ApiResult},
    domain::{
        authorization::{gate::Gate, policies::TicketPolicy},
        enums::Ability::TicketCreate,
        models::Ticket,
    },
    interface::{
        AppState,
        extractors::{AuthUser, ClientInfo, ValidatedJson},
    },
};

pub async fn show_ticket(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    ticket: Ticket,
) -> ApiResult<TicketResponse> {
    TicketPolicy::view(&user, &ticket)?;
    let response = state.ticket_service.show_ticket(ticket, user).await?;
    Ok(ApiResponse::success(
        response,
        "Ticket retrieved successfully.",
    ))
}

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
