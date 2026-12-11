use axum::extract::State;

use crate::{
    application::dtos::{
        CreateTicketRequest, DeleteTicketResponse, IndexTicketQuery, TicketListItemResponse,
        TicketResponse, TicketStatusRequest, UpdateTicketRequest,
    },
    common::{ApiResponse, ApiResult},
    domain::{
        authorization::{gate::Gate, policies::TicketPolicy},
        enums::Ability::{TicketCreate, TicketViewAny},
        models::Ticket,
    },
    interface::{
        AppState,
        extractors::{AuthUser, ClientInfo, ValidatedJson, ValidatedQuery},
    },
};

pub async fn index_ticket(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    ValidatedQuery(query): ValidatedQuery<IndexTicketQuery>,
) -> ApiResult<Vec<TicketListItemResponse>> {
    Gate::check(&user, TicketViewAny)?;
    let (data, meta) = state.ticket_service.list_ticket(query, user).await?;

    Ok(ApiResponse::paginated(
        data,
        meta,
        "Tickets retrieved successfully.",
    ))
}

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
    TicketPolicy::create(&user)?;
    let response = state
        .ticket_service
        .create_ticket(payload, user, client)
        .await?;
    Ok(ApiResponse::created(
        response,
        "Ticket created successfully.",
    ))
}

pub async fn update_ticket(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    client: ClientInfo,
    ticket: Ticket,
    ValidatedJson(payload): ValidatedJson<UpdateTicketRequest>,
) -> ApiResult<TicketResponse> {
    TicketPolicy::update(&user, &ticket)?;
    let response = state
        .ticket_service
        .update_ticket(payload, ticket, user, client)
        .await?;

    Ok(ApiResponse::success(
        response,
        "Ticket updated successfully.",
    ))
}

pub async fn delete_ticket(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    client: ClientInfo,
    ticket: Ticket,
) -> ApiResult<DeleteTicketResponse> {
    TicketPolicy::delete(&user, &ticket)?;
    state
        .ticket_service
        .delete_ticket(ticket, user, client)
        .await?;
    let response = DeleteTicketResponse;
    Ok(ApiResponse::success(
        response,
        "Ticket deleted successfully.",
    ))
}

pub async fn transition(
    State(state): State<AppState>,
    AuthUser(user, _): AuthUser,
    client: ClientInfo,
    ticket: Ticket,
    ValidatedJson(payload): ValidatedJson<TicketStatusRequest>,
) -> ApiResult<TicketResponse> {
    TicketPolicy::change_status(&user, &ticket)?;
    let response = state
        .status_service
        .transition(payload, ticket, user, client)
        .await?;

    Ok(ApiResponse::success(
        response,
        "Status updated successfully.",
    ))
}
