use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, post, put},
};

use crate::interface::{
    AppState,
    handlers::{
        admin::{
            create_category, create_department, create_priority, delete_category,
            delete_department, delete_priority, get_categories, get_departments, get_priorities,
            show_category, show_department, show_priority, update_category, update_department,
            update_priority,
        },
        auth::{login, logout, show, update, update_password},
        health_check,
        ticket::{
            create_ticket, delete_ticket, index_ticket, show_ticket, transition, update_ticket,
        },
    },
    middleware::{create_trace_layer, ensure_password_checked, rate_limit_api, rate_limit_login},
};

pub fn create_router(state: AppState) -> Router {
    let public_routes = Router::new().route("/health", get(health_check)).route(
        "/login",
        post(login).route_layer(from_fn_with_state(state.clone(), rate_limit_login)),
    );

    let auth_basic_routes = Router::new()
        .route("/logout", post(logout))
        .route("/me/password", put(update_password));

    let protected_routes = Router::new()
        .route("/me", get(show).put(update))
        .merge(ticket_category_routes())
        .merge(ticket_priority_routes())
        .merge(department_routes())
        .merge(ticket_routes())
        .layer(from_fn_with_state(state.clone(), ensure_password_checked));

    let api_routes = Router::new()
        .merge(public_routes)
        .merge(auth_basic_routes)
        .merge(protected_routes);

    Router::new()
        .nest("/api", api_routes)
        .layer(from_fn_with_state(state.clone(), rate_limit_api))
        .layer(create_trace_layer())
        .with_state(state)
}

fn ticket_category_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/ticket-categories",
            get(get_categories).post(create_category),
        )
        .route(
            "/ticket-categories/{id}",
            get(show_category)
                .put(update_category)
                .delete(delete_category),
        )
}

fn ticket_priority_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/ticket-priorities",
            get(get_priorities).post(create_priority),
        )
        .route(
            "/ticket-priorities/{id}",
            get(show_priority)
                .put(update_priority)
                .delete(delete_priority),
        )
}

fn department_routes() -> Router<AppState> {
    Router::new()
        .route("/departments", get(get_departments).post(create_department))
        .route(
            "/departments/{id}",
            get(show_department)
                .put(update_department)
                .delete(delete_department),
        )
}

fn ticket_routes() -> Router<AppState> {
    Router::new()
        .route("/tickets", get(index_ticket).post(create_ticket))
        .route(
            "/tickets/{id}",
            get(show_ticket).put(update_ticket).delete(delete_ticket),
        )
        .route("/tickets/{id}/status", post(transition))
}
