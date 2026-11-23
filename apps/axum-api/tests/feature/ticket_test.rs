use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use bantuit::domain::enums::{RoleName, UserStatus};
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

use crate::common::{
    assign_test_asset, insert_test_asset, insert_test_user, response_json, setup_test_app,
};

#[tokio::test]
async fn test_create_ticket_unauthenticated_returns_401() {
    let (_state, app) = setup_test_app().await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Laptop mati",
                "description": "Tidak bisa boot",
                "category_id": 1,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_create_ticket_blocked_if_user_must_change_password() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        true, // must_change_password = true
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Laptop mati",
                "description": "Tidak bisa boot",
                "category_id": 1,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let json = response_json(response).await;
    assert_eq!(json["success"], false);
    assert_eq!(json["message"], "Password change required.");
}

#[tokio::test]
async fn test_create_ticket_fails_on_empty_title_422() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "   ",
                "description": "Deskripsi yang valid",
                "category_id": 1,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let json = response_json(response).await;
    assert_eq!(json["success"], false);
    let title_errors = json["errors"]["title"].as_array().expect("Harus ada error pada field title");
    assert!(title_errors.iter().any(|e| e.as_str().unwrap().contains("Judul tiket wajib diisi")));
}

#[tokio::test]
async fn test_create_ticket_fails_on_title_exceeding_200_chars_422() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "A".repeat(201),
                "description": "Deskripsi yang valid",
                "category_id": 1,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let json = response_json(response).await;
    assert_eq!(json["success"], false);
    let title_errors = json["errors"]["title"].as_array().expect("Harus ada error pada field title");
    assert!(title_errors.iter().any(|e| e.as_str().unwrap().contains("200 karakter")));
}

#[tokio::test]
async fn test_create_ticket_fails_on_empty_description_422() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "   ",
                "category_id": 1,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let json = response_json(response).await;
    assert_eq!(json["success"], false);
    let desc_errors = json["errors"]["description"].as_array().expect("Harus ada error pada field description");
    assert!(desc_errors.iter().any(|e| e.as_str().unwrap().contains("Deskripsi wajib diisi")));
}

#[tokio::test]
async fn test_create_ticket_fails_on_invalid_category_or_priority_422() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    // Kategori tidak valid
    let req_invalid_cat = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "Deskripsi Valid",
                "category_id": 99999,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let res_cat = app.clone().oneshot(req_invalid_cat).await.unwrap();
    assert_eq!(res_cat.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_cat = response_json(res_cat).await;
    assert_eq!(
        json_cat["errors"]["category_id"][0],
        "Kategori yang dipilih tidak valid."
    );

    // Prioritas tidak valid
    let req_invalid_prio = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "Deskripsi Valid",
                "category_id": 1,
                "priority_id": 99999
            })
            .to_string(),
        ))
        .unwrap();

    let res_prio = app.oneshot(req_invalid_prio).await.unwrap();
    assert_eq!(res_prio.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_prio = response_json(res_prio).await;
    assert_eq!(
        json_prio["errors"]["priority_id"][0],
        "Prioritas yang dipilih tidak valid."
    );
}

#[tokio::test]
async fn test_create_ticket_fails_on_nonexistent_or_unassigned_asset_422() {
    let (state, app) = setup_test_app().await;

    let (employee_a, token_a, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let (employee_b, _token_b, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    // 1. Asset non-existent
    let non_existent_asset_id = Uuid::now_v7();
    let req_nonexistent = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "Deskripsi Valid",
                "category_id": 1,
                "priority_id": 1,
                "asset_id": non_existent_asset_id
            })
            .to_string(),
        ))
        .unwrap();

    let res_nonexistent = app.clone().oneshot(req_nonexistent).await.unwrap();
    assert_eq!(res_nonexistent.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_nonexistent = response_json(res_nonexistent).await;
    assert_eq!(
        json_nonexistent["errors"]["asset_id"][0],
        "Asset yang dipilih tidak valid."
    );

    // 2. Asset assigned ke employee B, coba dipakai employee A
    let (other_asset_id, _) = insert_test_asset(&state.pool, "Lenovo B", "assigned").await;
    assign_test_asset(&state.pool, other_asset_id, employee_b.id).await;

    let req_other_asset = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "Deskripsi Valid",
                "category_id": 1,
                "priority_id": 1,
                "asset_id": other_asset_id
            })
            .to_string(),
        ))
        .unwrap();

    let res_other = app.clone().oneshot(req_other_asset).await.unwrap();
    assert_eq!(res_other.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_other = response_json(res_other).await;
    assert_eq!(
        json_other["errors"]["asset_id"][0],
        "Asset yang dipilih tidak sedang ter-assign kepada Anda."
    );

    // 3. Asset dengan status retired
    let (retired_asset_id, _) = insert_test_asset(&state.pool, "Old PC", "retired").await;
    assign_test_asset(&state.pool, retired_asset_id, employee_a.id).await;

    let req_retired = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Judul Valid",
                "description": "Deskripsi Valid",
                "category_id": 1,
                "priority_id": 1,
                "asset_id": retired_asset_id
            })
            .to_string(),
        ))
        .unwrap();

    let res_retired = app.oneshot(req_retired).await.unwrap();
    assert_eq!(res_retired.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_retired = response_json(res_retired).await;
    assert_eq!(
        json_retired["errors"]["asset_id"][0],
        "Asset yang dipilih sudah tidak aktif."
    );
}

#[tokio::test]
async fn test_create_ticket_success_as_employee() {
    let (state, app) = setup_test_app().await;

    let (employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    // Prioritas 2 (High, 240 menit)
    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Laptop mati total",
                "description": "Tidak bisa booting setelah update",
                "category_id": 1,
                "priority_id": 2
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let json = response_json(response).await;

    assert_eq!(json["success"], true);
    assert_eq!(json["message"], "Ticket created successfully.");

    let data = &json["data"];
    assert_eq!(data["title"], "Laptop mati total");
    assert_eq!(data["description"], "Tidak bisa booting setelah update");
    assert_eq!(data["status"]["id"], 1);
    assert_eq!(data["status"]["name"], "OPEN");
    assert_eq!(data["priority"]["id"], 2);
    assert_eq!(data["priority"]["name"], "High");
    assert_eq!(data["priority"]["sla_minutes"], 240);
    assert_eq!(data["category"]["id"], 1);
    assert_eq!(data["category"]["name"], "Hardware");
    assert_eq!(data["reporter"]["id"], employee.id.to_string());
    assert_eq!(data["reporter"]["full_name"], employee.full_name);
    assert_eq!(data["sla_duration_minutes"], 240);
    assert!(data["sla_deadline"].is_string());
    assert_eq!(data["sla_breached"], false);
    assert_eq!(data["sla_status"], "on_track");
    assert!(data["sla_remaining_minutes"].is_number());
    assert_eq!(data["comments_count"], 0);
    assert_eq!(data["attachments_count"], 0);

    let ticket_number = data["ticket_number"].as_str().unwrap();
    assert!(
        ticket_number.starts_with("TCK-"),
        "Format ticket_number harus TCK-XXXX, dapat: {ticket_number}"
    );

    let ticket_id: Uuid = data["id"].as_str().unwrap().parse().unwrap();

    // Verifikasi Database State
    let ticket_row = sqlx::query!(
        "SELECT ticket_number, status_id, reporter_id, sla_duration_minutes, sla_breached FROM tickets WHERE id = $1",
        ticket_id
    )
    .fetch_one(&state.pool)
    .await
    .expect("Tiket harus tersimpan di database");

    assert_eq!(ticket_row.ticket_number, ticket_number);
    assert_eq!(ticket_row.status_id, 1);
    assert_eq!(ticket_row.reporter_id, employee.id);
    assert_eq!(ticket_row.sla_duration_minutes, 240);
    assert_eq!(ticket_row.sla_breached, false);

    // Verifikasi Ticket History
    let history_row = sqlx::query!(
        "SELECT field_change, old_value, new_value FROM ticket_histories WHERE ticket_id = $1",
        ticket_id
    )
    .fetch_one(&state.pool)
    .await
    .expect("Riwayat tiket awal harus tercatat");

    assert_eq!(history_row.field_change, "status_id");
    assert_eq!(history_row.old_value, None);
    assert_eq!(history_row.new_value, Some("OPEN".to_string()));

    // Verifikasi Audit Log
    let audit_row = sqlx::query!(
        "SELECT action, module, description FROM audit_logs WHERE module_id = $1",
        ticket_id.to_string()
    )
    .fetch_one(&state.pool)
    .await
    .expect("Audit log harus tercatat");

    assert_eq!(audit_row.action, "create");
    assert_eq!(audit_row.module, "ticket");
    assert_eq!(
        audit_row.description,
        Some(format!("Ticket #{ticket_number} dibuat."))
    );
}

#[tokio::test]
async fn test_create_ticket_with_assigned_asset_success() {
    let (state, app) = setup_test_app().await;

    let (employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let (asset_id, asset_tag) = insert_test_asset(&state.pool, "MacBook Pro", "assigned").await;
    assign_test_asset(&state.pool, asset_id, employee.id).await;

    let request = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Keyboard Rusak",
                "description": "Tombol spasi tidak merespons",
                "category_id": 1,
                "priority_id": 3,
                "asset_id": asset_id
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let json = response_json(response).await;

    assert_eq!(json["success"], true);

    let asset_data = &json["data"]["asset"];
    assert_eq!(asset_data["id"], asset_id.to_string());
    assert_eq!(asset_data["name"], "MacBook Pro");
    assert_eq!(asset_data["asset_tag"], asset_tag);
}

#[tokio::test]
async fn test_create_ticket_sequential_numbering() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let mut ticket_numbers = Vec::new();

    for i in 1..=5 {
        let request = Request::builder()
            .uri("/api/tickets")
            .method("POST")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "title": format!("Tiket Ke-{i}"),
                    "description": format!("Deskripsi tiket ke-{i}"),
                    "category_id": 1,
                    "priority_id": 1
                })
                .to_string(),
            ))
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let json = response_json(response).await;
        let num = json["data"]["ticket_number"].as_str().unwrap().to_string();
        ticket_numbers.push(num);
    }

    assert_eq!(ticket_numbers.len(), 5);
    // Pastikan seluruh nomor tiket unik
    let mut deduped = ticket_numbers.clone();
    deduped.sort();
    deduped.dedup();
    assert_eq!(deduped.len(), 5, "Nomor tiket tidak boleh ada yang terduplikasi");
}
