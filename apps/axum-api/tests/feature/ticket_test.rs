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

#[tokio::test]
async fn test_show_ticket_unauthenticated_returns_401() {
    let (_state, app) = setup_test_app().await;
    let random_id = Uuid::now_v7();

    let request = Request::builder()
        .uri(format!("/api/tickets/{random_id}"))
        .method("GET")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_show_ticket_blocked_if_user_must_change_password() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        true,
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri(format!("/api/tickets/{}", Uuid::now_v7()))
        .method("GET")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let json = response_json(response).await;
    assert_eq!(json["success"], false);
    assert_eq!(json["message"], "Password change required.");
}

#[tokio::test]
async fn test_show_ticket_invalid_uuid_returns_400_and_not_found_returns_404() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    // 1. Format UUID tidak valid -> 400
    let req_bad = Request::builder()
        .uri("/api/tickets/bukan-uuid")
        .method("GET")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();

    let res_bad = app.clone().oneshot(req_bad).await.unwrap();
    assert_eq!(res_bad.status(), StatusCode::BAD_REQUEST);

    // 2. UUID valid tetapi tidak ada di DB -> 404
    let req_not_found = Request::builder()
        .uri(format!("/api/tickets/{}", Uuid::now_v7()))
        .method("GET")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();

    let res_not_found = app.oneshot(req_not_found).await.unwrap();
    assert_eq!(res_not_found.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_show_ticket_employee_can_view_own_ticket_and_gets_404_for_others() {
    let (state, app) = setup_test_app().await;

    let (employee_a, token_a, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;
    let (_employee_b, token_b, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    // Employee A membuat tiket
    let create_req = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Printer Macet",
                "description": "Kertas tersangkut di tray 2",
                "category_id": 1,
                "priority_id": 2
            })
            .to_string(),
        ))
        .unwrap();

    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let create_json = response_json(create_res).await;
    let ticket_id = create_json["data"]["id"].as_str().unwrap();

    // Employee A melihat tiketnya sendiri -> 200 OK
    let show_a = Request::builder()
        .uri(format!("/api/tickets/{ticket_id}"))
        .method("GET")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .body(Body::empty())
        .unwrap();

    let res_a = app.clone().oneshot(show_a).await.unwrap();
    assert_eq!(res_a.status(), StatusCode::OK);
    let json_a = response_json(res_a).await;
    assert_eq!(json_a["success"], true);
    assert_eq!(json_a["message"], "Ticket retrieved successfully.");
    assert_eq!(json_a["data"]["id"], ticket_id);
    assert_eq!(json_a["data"]["reporter"]["id"], employee_a.id.to_string());
    assert_eq!(json_a["data"]["status"]["name"], "OPEN");
    assert_eq!(json_a["data"]["sla_status"], "on_track");

    // Employee B mencoba melihat tiket Employee A -> 404 Not Found (anti ID enumeration)
    let show_b = Request::builder()
        .uri(format!("/api/tickets/{ticket_id}"))
        .method("GET")
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap();

    let res_b = app.oneshot(show_b).await.unwrap();
    assert_eq!(res_b.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_show_ticket_privileged_roles_can_view_any_ticket() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;
    let (_tech, tech_token, _) = insert_test_user(
        &state.pool,
        RoleName::Technician,
        false,
        UserStatus::Active,
    )
    .await;
    let (_manager, mgr_token, _) = insert_test_user(
        &state.pool,
        RoleName::Manager,
        false,
        UserStatus::Active,
    )
    .await;
    let (_admin, admin_token, _) = insert_test_user(
        &state.pool,
        RoleName::Administrator,
        false,
        UserStatus::Active,
    )
    .await;

    let create_req = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "VPN Error",
                "description": "Tidak bisa konek VPN kantor",
                "category_id": 3,
                "priority_id": 1
            })
            .to_string(),
        ))
        .unwrap();

    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Technician melihat tiket OPEN -> 200 OK & available_actions = ["start"]
    let res_tech = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_tech.status(), StatusCode::OK);
    let json_tech = response_json(res_tech).await;
    assert_eq!(json_tech["data"]["available_actions"], json!(["start"]));
    assert_eq!(
        json_tech["data"]["editable_fields"],
        json!(["title", "description", "category_id"])
    );

    // Manager melihat tiket OPEN -> 200 OK & available_actions lengkap
    let res_mgr = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_mgr.status(), StatusCode::OK);
    let json_mgr = response_json(res_mgr).await;
    assert_eq!(
        json_mgr["data"]["available_actions"],
        json!(["assign", "cancel", "change_priority", "comment", "attach", "edit"])
    );

    // Admin melihat tiket OPEN -> 200 OK
    let res_admin = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_admin.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_show_ticket_includes_soft_deleted_asset_with_deleted_flag() {
    let (state, app) = setup_test_app().await;

    let (employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let (asset_id, asset_tag) = insert_test_asset(&state.pool, "Dell Latitude", "assigned").await;
    assign_test_asset(&state.pool, asset_id, employee.id).await;

    let create_req = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Layar Flicker",
                "description": "Layar berkedip saat baterai lemah",
                "category_id": 1,
                "priority_id": 2,
                "asset_id": asset_id
            })
            .to_string(),
        ))
        .unwrap();

    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Saat asset aktif: key "deleted" tidak disertakan
    let res_active = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_active.status(), StatusCode::OK);
    let json_active = response_json(res_active).await;
    assert_eq!(json_active["data"]["asset"]["asset_tag"], asset_tag);
    assert!(json_active["data"]["asset"].get("deleted").is_none());

    // Soft-delete asset -> detail tiket tetap 200 OK dengan asset.deleted == true (BR-015)
    sqlx::query("UPDATE assets SET deleted_at = NOW() WHERE id = $1")
        .bind(asset_id)
        .execute(&state.pool)
        .await
        .unwrap();

    let res_deleted = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_deleted.status(), StatusCode::OK);
    let json_deleted = response_json(res_deleted).await;
    assert_eq!(json_deleted["data"]["asset"]["id"], asset_id.to_string());
    assert_eq!(json_deleted["data"]["asset"]["deleted"], true);
}

#[tokio::test]
async fn test_show_ticket_resolved_stays_on_track_and_closed_has_empty_actions() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;
    let (_manager, mgr_token, _) = insert_test_user(
        &state.pool,
        RoleName::Manager,
        false,
        UserStatus::Active,
    )
    .await;

    let create_req = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Monitor Mati",
                "description": "Tidak ada sinyal HDMI",
                "category_id": 1,
                "priority_id": 2
            })
            .to_string(),
        ))
        .unwrap();

    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // Simulasikan tiket RESOLVED tepat waktu sebelum deadline, lalu waktu sekarang sudah lewat deadline
    sqlx::query(
        "UPDATE tickets SET status_id = 4, resolved_at = NOW(), closed_at = NULL, sla_deadline = NOW() - INTERVAL '1 hour', sla_breached = FALSE WHERE id = $1",
    )
    .bind(ticket_id)
    .execute(&state.pool)
    .await
    .unwrap();

    let res_resolved = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_resolved.status(), StatusCode::OK);
    let json_resolved = response_json(res_resolved).await;
    assert_eq!(json_resolved["data"]["status"]["name"], "RESOLVED");
    assert_eq!(json_resolved["data"]["sla_status"], "on_track");
    assert!(json_resolved["data"]["sla_remaining_minutes"].is_null());
    assert_eq!(
        json_resolved["data"]["available_actions"],
        json!(["close", "reopen", "comment", "attach", "edit"])
    );

    // Simulasikan tiket CLOSED -> available_actions & editable_fields wajib kosong
    sqlx::query("UPDATE tickets SET status_id = 5, closed_at = NOW() WHERE id = $1")
        .bind(ticket_id)
        .execute(&state.pool)
        .await
        .unwrap();

    let res_closed = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_closed.status(), StatusCode::OK);
    let json_closed = response_json(res_closed).await;
    assert_eq!(json_closed["data"]["status"]["name"], "CLOSED");
    assert_eq!(json_closed["data"]["available_actions"], json!([]));
    assert_eq!(json_closed["data"]["editable_fields"], json!([]));
}

#[tokio::test]
async fn test_show_ticket_counts_active_comments_and_attachments() {
    let (state, app) = setup_test_app().await;

    let (employee, token, _) = insert_test_user(
        &state.pool,
        RoleName::Employee,
        false,
        UserStatus::Active,
    )
    .await;

    let create_req = Request::builder()
        .uri("/api/tickets")
        .method("POST")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Butuh Akses Git",
                "description": "Mohon tambahkan akses ke repo internal",
                "category_id": 4,
                "priority_id": 3
            })
            .to_string(),
        ))
        .unwrap();

    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // Sisipkan 1 komentar aktif, 1 komentar soft-deleted, dan 1 attachment
    sqlx::query(
        "INSERT INTO ticket_comments (id, ticket_id, user_id, body) VALUES ($1, $2, $3, 'Komentar aktif')",
    )
    .bind(Uuid::now_v7())
    .bind(ticket_id)
    .bind(employee.id)
    .execute(&state.pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO ticket_comments (id, ticket_id, user_id, body, deleted_at) VALUES ($1, $2, $3, 'Komentar terhapus', NOW())",
    )
    .bind(Uuid::now_v7())
    .bind(ticket_id)
    .bind(employee.id)
    .execute(&state.pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO ticket_attachments (id, ticket_id, uploaded_by, original_filename, stored_filename, mime_type, file_size, storage_path) VALUES ($1, $2, $3, 'bukti.png', 'abc.png', 'image/png', 1024, 'tickets/abc.png')",
    )
    .bind(Uuid::now_v7())
    .bind(ticket_id)
    .bind(employee.id)
    .execute(&state.pool)
    .await
    .unwrap();

    let res = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = response_json(res).await;
    assert_eq!(json["data"]["comments_count"], 1);
    assert_eq!(json["data"]["attachments_count"], 1);
}

#[tokio::test]
async fn test_update_ticket_unauthenticated_returns_401() {
    let (_state, app) = setup_test_app().await;
    let random_id = Uuid::now_v7();

    let request = Request::builder()
        .uri(format!("/api/tickets/{random_id}"))
        .method("PUT")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "title": "Updated" }).to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_update_ticket_blocked_if_user_must_change_password() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, true, UserStatus::Active).await;

    let request = Request::builder()
        .uri(format!("/api/tickets/{}", Uuid::now_v7()))
        .method("PUT")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "title": "Updated" }).to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_update_ticket_other_employee_returns_404() {
    let (state, app) = setup_test_app().await;

    let (_employee_a, token_a, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_employee_b, token_b, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Tiket A",
                        "description": "Deskripsi A",
                        "category_id": 1,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let res_b = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "title": "Dibajak B" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_b.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_update_ticket_employee_updates_title_description_and_ignores_category_id() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Judul Awal",
                        "description": "Deskripsi Awal",
                        "category_id": 1,
                        "priority_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let created_json = response_json(create_res).await;
    let ticket_id: Uuid = created_json["data"]["id"].as_str().unwrap().parse().unwrap();
    let ticket_number = created_json["data"]["ticket_number"].as_str().unwrap();

    // Employee mencoba update title, description, DAN category_id=2
    let update_res = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Updated Title",
                        "description": "Updated Description",
                        "category_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(update_res.status(), StatusCode::OK);
    let update_json = response_json(update_res).await;
    assert_eq!(update_json["success"], true);
    assert_eq!(update_json["message"], "Ticket updated successfully.");
    assert_eq!(update_json["data"]["title"], "Updated Title");
    assert_eq!(update_json["data"]["description"], "Updated Description");
    // category_id harus tetap 1 (BR-009)
    assert_eq!(update_json["data"]["category"]["id"], 1);
    assert_eq!(update_json["data"]["category"]["name"], "Hardware");

    // Verifikasi ticket_histories: hanya 1 initial status_id + 2 perubahan (title, description)
    let histories = sqlx::query!(
        "SELECT field_change, old_value, new_value FROM ticket_histories WHERE ticket_id = $1 ORDER BY created_at ASC",
        ticket_id
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();

    assert_eq!(histories.len(), 3);
    assert!(histories.iter().any(|h| h.field_change == "title"
        && h.old_value.as_deref() == Some("Judul Awal")
        && h.new_value.as_deref() == Some("Updated Title")));
    assert!(histories.iter().any(|h| h.field_change == "description"
        && h.old_value.as_deref() == Some("Deskripsi Awal")
        && h.new_value.as_deref() == Some("Updated Description")));
    assert!(!histories.iter().any(|h| h.field_change == "category_id"));

    // Verifikasi audit_logs untuk update
    let audit = sqlx::query!(
        "SELECT description, old_data, new_data FROM audit_logs WHERE module_id = $1 AND action = 'update'",
        ticket_id.to_string()
    )
    .fetch_one(&state.pool)
    .await
    .expect("Audit log update harus tercatat");

    assert_eq!(
        audit.description,
        Some(format!("Ticket #{ticket_number} diperbarui."))
    );
    let new_data = audit.new_data.unwrap();
    assert_eq!(new_data["title"], "Updated Title");
    assert_eq!(new_data["description"], "Updated Description");
    assert!(new_data.get("category_id").is_none());
}

#[tokio::test]
async fn test_update_ticket_technician_can_update_category_id_and_logs_category_name_history() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_tech, tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Aplikasi Crash",
                        "description": "Error saat dibuka",
                        "category_id": 1,
                        "priority_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // Technician mengubah category_id dari 1 (Hardware) ke 2 (Software) tanpa mengubah title
    let update_res = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Aplikasi Crash",
                        "category_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(update_res.status(), StatusCode::OK);
    let update_json = response_json(update_res).await;
    assert_eq!(update_json["data"]["category"]["id"], 2);
    assert_eq!(update_json["data"]["category"]["name"], "Software");

    // Verifikasi history: tidak ada entry 'title' karena nilainya tidak berubah,
    // dan 'category_id' menyimpan nama kategori ("Hardware" -> "Software")
    let histories = sqlx::query!(
        "SELECT field_change, old_value, new_value FROM ticket_histories WHERE ticket_id = $1",
        ticket_id
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();

    assert!(!histories.iter().any(|h| h.field_change == "title"));
    assert!(histories.iter().any(|h| h.field_change == "category_id"
        && h.old_value.as_deref() == Some("Hardware")
        && h.new_value.as_deref() == Some("Software")));
}

#[tokio::test]
async fn test_update_ticket_resolved_editable_and_closed_rejected_403_even_for_admin() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_admin, admin_token, _) = insert_test_user(
        &state.pool,
        RoleName::Administrator,
        false,
        UserStatus::Active,
    )
    .await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Typo Judul",
                        "description": "Deskripsi awal",
                        "category_id": 1,
                        "priority_id": 3
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // 1. Set RESOLVED -> reporter masih bisa edit
    sqlx::query("UPDATE tickets SET status_id = 4, resolved_at = NOW() WHERE id = $1")
        .bind(ticket_id)
        .execute(&state.pool)
        .await
        .unwrap();

    let res_resolved = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "title": "Fixed typo" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_resolved.status(), StatusCode::OK);
    assert_eq!(
        response_json(res_resolved).await["data"]["title"],
        "Fixed typo"
    );

    // 2. Set CLOSED -> Employee ditolak 403
    sqlx::query("UPDATE tickets SET status_id = 5, closed_at = NOW() WHERE id = $1")
        .bind(ticket_id)
        .execute(&state.pool)
        .await
        .unwrap();

    let res_closed_emp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "title": "Should fail" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_closed_emp.status(), StatusCode::FORBIDDEN);

    // 3. CLOSED juga ditolak 403 untuk Admin
    let res_closed_admin = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "title": "Admin try" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_closed_admin.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_update_ticket_rejects_prohibited_fields_and_invalid_category_422() {
    let (state, app) = setup_test_app().await;

    let (_employee, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Test Prohibited",
                        "description": "Deskripsi valid",
                        "category_id": 1,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let ticket_id = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // 1. Kirim field prohibited (status_id, technician_id, sla_deadline: null)
    let res_prohibited = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Test",
                        "status_id": 3,
                        "technician_id": 999,
                        "sla_deadline": null
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_prohibited.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_prohibited = response_json(res_prohibited).await;
    assert_eq!(
        json_prohibited["errors"]["status_id"][0],
        "Status tiket tidak dapat diubah lewat update umum."
    );
    assert_eq!(
        json_prohibited["errors"]["technician_id"][0],
        "Teknisi tiket tidak dapat diubah lewat update umum."
    );
    assert_eq!(
        json_prohibited["errors"]["sla_deadline"][0],
        "Batas waktu SLA tidak dapat diubah."
    );

    // 2. Kirim category_id tidak valid -> 422
    let res_invalid_cat = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("PUT")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "category_id": 99999 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_invalid_cat.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let json_cat = response_json(res_invalid_cat).await;
    assert_eq!(
        json_cat["errors"]["category_id"][0],
        "Kategori yang dipilih tidak valid."
    );
}

#[tokio::test]
async fn test_delete_ticket_unauthenticated_returns_401() {
    let (_state, app) = setup_test_app().await;

    let request = Request::builder()
        .uri(format!("/api/tickets/{}", Uuid::now_v7()))
        .method("DELETE")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_delete_ticket_blocked_if_user_must_change_password() {
    let (state, app) = setup_test_app().await;

    let (_admin, token, _) = insert_test_user(
        &state.pool,
        RoleName::Administrator,
        true,
        UserStatus::Active,
    )
    .await;

    let request = Request::builder()
        .uri(format!("/api/tickets/{}", Uuid::now_v7()))
        .method("DELETE")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_delete_ticket_invalid_uuid_and_not_found() {
    let (state, app) = setup_test_app().await;

    let (_admin, token, _) = insert_test_user(
        &state.pool,
        RoleName::Administrator,
        false,
        UserStatus::Active,
    )
    .await;

    let res_bad = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets/bukan-uuid")
                .method("DELETE")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad.status(), StatusCode::BAD_REQUEST);

    let res_not_found = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{}", Uuid::now_v7()))
                .method("DELETE")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_not_found.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_delete_ticket_forbidden_for_non_admin_roles() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_tech, tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (_mgr, mgr_token, _) =
        insert_test_user(&state.pool, RoleName::Manager, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Tiket Tidak Boleh Dihapus Non-Admin",
                        "description": "Deskripsi valid",
                        "category_id": 1,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    for token in [&emp_token, &tech_token, &mgr_token] {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/tickets/{ticket_id}"))
                    .method("DELETE")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    // Pastikan tiket masih aktif di database
    let row = sqlx::query!("SELECT deleted_at FROM tickets WHERE id = $1", ticket_id)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(row.deleted_at.is_none());
}

#[tokio::test]
async fn test_delete_ticket_success_for_admin_soft_deletes_and_logs_audit() {
    let (state, app) = setup_test_app().await;

    let (_employee, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_admin, admin_token, _) = insert_test_user(
        &state.pool,
        RoleName::Administrator,
        false,
        UserStatus::Active,
    )
    .await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Tiket Untuk Dihapus Admin",
                        "description": "Deskripsi tiket",
                        "category_id": 1,
                        "priority_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let created_json = response_json(create_res).await;
    let ticket_id: Uuid = created_json["data"]["id"].as_str().unwrap().parse().unwrap();
    let ticket_number = created_json["data"]["ticket_number"].as_str().unwrap();

    // Admin menghapus tiket -> 200 OK
    let delete_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("DELETE")
                .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_res.status(), StatusCode::OK);
    let delete_json = response_json(delete_res).await;
    assert_eq!(delete_json["success"], true);
    assert_eq!(delete_json["message"], "Ticket deleted successfully.");
    assert!(delete_json["data"].is_null());

    // Verifikasi soft-delete (row masih ada dengan deleted_at terisi)
    let row = sqlx::query!("SELECT deleted_at FROM tickets WHERE id = $1", ticket_id)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(row.deleted_at.is_some());

    // Verifikasi audit log
    let audit = sqlx::query!(
        "SELECT action, module, description FROM audit_logs WHERE module_id = $1 AND action = 'delete'",
        ticket_id.to_string()
    )
    .fetch_one(&state.pool)
    .await
    .expect("Audit log delete harus tercatat");
    assert_eq!(audit.module, "ticket");
    assert_eq!(
        audit.description,
        Some(format!("Ticket #{ticket_number} dihapus."))
    );

    // GET dan DELETE ulang mengembalikan 404 Not Found
    let get_after = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_after.status(), StatusCode::NOT_FOUND);

    let delete_again = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}"))
                .method("DELETE")
                .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_again.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_index_ticket_unauthenticated_and_must_change_password() {
    let (state, app) = setup_test_app().await;

    let res_unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_unauth.status(), StatusCode::UNAUTHORIZED);

    let (_emp, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, true, UserStatus::Active).await;
    let res_pwd = app
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_pwd.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_index_ticket_employee_scoped_to_own_and_ignores_reporter_id_and_deleted() {
    let (state, app) = setup_test_app().await;

    let (emp_a, token_a, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_emp_b, token_b, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    // Employee A buat 3 tiket aktif + 1 tiket yang nanti di-soft-delete
    let mut ticket_ids_a = Vec::new();
    for i in 1..=4 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("EmpA Ticket {i}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        ticket_ids_a.push(
            response_json(res).await["data"]["id"]
                .as_str()
                .unwrap()
                .parse::<Uuid>()
                .unwrap(),
        );
    }

    // Soft-delete tiket ke-4 milik Employee A
    sqlx::query("UPDATE tickets SET deleted_at = NOW() WHERE id = $1")
        .bind(ticket_ids_a[3])
        .execute(&state.pool)
        .await
        .unwrap();

    // Employee B buat 2 tiket
    let mut emp_b_id = String::new();
    for i in 1..=2 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("EmpB Ticket {i}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        emp_b_id = response_json(res).await["data"]["reporter"]["id"]
            .as_str()
            .unwrap()
            .to_string();
    }

    // Employee A hanya melihat 3 tiket aktif miliknya
    let res_a = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_a.status(), StatusCode::OK);
    let json_a = response_json(res_a).await;
    assert_eq!(json_a["meta"]["total"], 3);
    for item in json_a["data"].as_array().unwrap() {
        assert_eq!(item["reporter"]["id"], emp_a.id.to_string());
    }

    // Employee A mencoba filter ?reporter_id=emp_b -> tetap diabaikan, hanya melihat tiketnya sendiri (3)
    let res_spoof = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?reporter_id={emp_b_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_spoof.status(), StatusCode::OK);
    assert_eq!(response_json(res_spoof).await["meta"]["total"], 3);
}

#[tokio::test]
async fn test_index_ticket_search_and_wildcard_escaping() {
    let (state, app) = setup_test_app().await;

    let (_emp, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    let titles = [
        "Laptop 50% rusak",
        "Monitor_Screen mati",
        "Printer normal",
    ];
    let mut first_ticket_number = String::new();

    for (idx, title) in titles.iter().enumerate() {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": title,
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        if idx == 0 {
            first_ticket_number = response_json(res).await["data"]["ticket_number"]
                .as_str()
                .unwrap()
                .to_string();
        }
    }

    // Cari wildcard literal '%' -> harus cocok hanya 1 ("Laptop 50% rusak")
    let res_pct = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?search=%25")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_pct.status(), StatusCode::OK);
    let json_pct = response_json(res_pct).await;
    assert_eq!(json_pct["meta"]["total"], 1);
    assert_eq!(json_pct["data"][0]["title"], "Laptop 50% rusak");

    // Cari wildcard literal '_' -> harus cocok hanya 1 ("Monitor_Screen mati")
    let res_underscore = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?search=_")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_underscore.status(), StatusCode::OK);
    let json_underscore = response_json(res_underscore).await;
    assert_eq!(json_underscore["meta"]["total"], 1);
    assert_eq!(json_underscore["data"][0]["title"], "Monitor_Screen mati");

    // Cari berdasarkan ticket_number (case-insensitive)
    let res_num = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?search={}", first_ticket_number.to_lowercase()))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_num.status(), StatusCode::OK);
    assert_eq!(response_json(res_num).await["meta"]["total"], 1);
}

#[tokio::test]
async fn test_index_ticket_sla_status_filter_and_defensive_evaluation() {
    let (state, app) = setup_test_app().await;

    let (_emp, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    let mut ids = Vec::new();
    for i in 1..=4 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("SLA Test {i}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 1
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        ids.push(
            response_json(res).await["data"]["id"]
                .as_str()
                .unwrap()
                .parse::<Uuid>()
                .unwrap(),
        );
    }

    // Tiket 0: OPEN, sla_breached = false, deadline sudah lewat -> breached (defensif D-28)
    sqlx::query("UPDATE tickets SET sla_deadline = NOW() - INTERVAL '1 hour' WHERE id = $1")
        .bind(ids[0])
        .execute(&state.pool)
        .await
        .unwrap();

    // Tiket 1: OPEN, sla_breached = true -> breached
    sqlx::query("UPDATE tickets SET sla_breached = TRUE, sla_breached_at = NOW() WHERE id = $1")
        .bind(ids[1])
        .execute(&state.pool)
        .await
        .unwrap();

    // Tiket 2: RESOLVED (status_id=4), deadline sudah lewat, sla_breached = false -> on_track (D-28)
    sqlx::query("UPDATE tickets SET status_id = 4, resolved_at = NOW(), sla_deadline = NOW() - INTERVAL '2 hours', sla_breached = FALSE WHERE id = $1")
        .bind(ids[2])
        .execute(&state.pool)
        .await
        .unwrap();

    // Tiket 3: OPEN, deadline masa depan -> on_track (default)

    let res_breached = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?sla_status=breached")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_breached.status(), StatusCode::OK);
    let json_breached = response_json(res_breached).await;
    assert_eq!(json_breached["meta"]["total"], 2);
    for item in json_breached["data"].as_array().unwrap() {
        assert_eq!(item["sla_status"], "breached");
    }

    let res_on_track = app
        .oneshot(
            Request::builder()
                .uri("/api/tickets?sla_status=on_track")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_on_track.status(), StatusCode::OK);
    let json_on_track = response_json(res_on_track).await;
    assert_eq!(json_on_track["meta"]["total"], 2);
    for item in json_on_track["data"].as_array().unwrap() {
        assert_eq!(item["sla_status"], "on_track");
    }
}

#[tokio::test]
async fn test_index_ticket_privileged_filters_and_date_range() {
    let (state, app) = setup_test_app().await;

    let (emp, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (tech, _tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (_mgr, mgr_token, _) =
        insert_test_user(&state.pool, RoleName::Manager, false, UserStatus::Active).await;

    let (asset_id, _) = insert_test_asset(&state.pool, "ThinkPad Filter", "assigned").await;
    assign_test_asset(&state.pool, asset_id, emp.id).await;

    // Buat department khusus untuk test ini agar unik
    let dept_name = format!("Dept-{}", Uuid::new_v4().simple());
    let dept_id: i32 = sqlx::query_scalar!(
        "INSERT INTO departments (name, description, created_at, updated_at) VALUES ($1, $2, NOW(), NOW()) RETURNING id",
        dept_name,
        format!("Desc-{}", Uuid::new_v4().simple())
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();

    let tag = format!("TAG-{}", &Uuid::new_v4().simple().to_string()[..8]);

    // Tiket 1: cat=1, prio=1, asset_id=Some, dept=dept_id, assigned to tech, created 2024-01-15
    let r1 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": format!("{tag} Satu"),
                        "description": "Desc 1",
                        "category_id": 1,
                        "priority_id": 1,
                        "asset_id": asset_id
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let t1_id: Uuid = response_json(r1).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    sqlx::query("UPDATE tickets SET status_id = 2, technician_id = $2, department_id = $3, created_at = '2024-01-15T10:00:00Z' WHERE id = $1")
        .bind(t1_id)
        .bind(tech.id)
        .bind(dept_id)
        .execute(&state.pool)
        .await
        .unwrap();

    // Tiket 2: cat=2, prio=2, unassigned, status=4 (RESOLVED), created 2024-02-20
    let r2 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": format!("{tag} Dua"),
                        "description": "Desc 2",
                        "category_id": 2,
                        "priority_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let t2_id: Uuid = response_json(r2).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    sqlx::query("UPDATE tickets SET status_id = 4, resolved_at = NOW(), created_at = '2024-02-20T10:00:00Z' WHERE id = $1")
        .bind(t2_id)
        .execute(&state.pool)
        .await
        .unwrap();

    // Cek filter multi-ID status_id=2,4 + search tag
    let res_status = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?search={tag}&status_id=2,4"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_status).await["meta"]["total"], 2);

    // Cek filter priority_id=1 + category_id=1
    let res_prio_cat = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?search={tag}&priority_id=1&category_id=1"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_prio_cat).await["meta"]["total"], 1);

    // Cek filter technician_id={tech.id} (tanpa search, UUID unik)
    let res_tech = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?technician_id={}", tech.id))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_tech).await["meta"]["total"], 1);

    // Cek filter technician_id=unassigned + tag
    let res_unassigned = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?search={tag}&technician_id=unassigned"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_unassigned).await["meta"]["total"], 1);

    // Cek filter reporter_id={emp.id}
    let res_rep = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?reporter_id={}", emp.id))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_rep).await["meta"]["total"], 2);

    // Cek filter department_id={dept_id}
    let res_dept = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?department_id={dept_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_dept).await["meta"]["total"], 1);

    // Cek filter asset_id={asset_id}
    let res_asset = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets?asset_id={asset_id}"))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_asset).await["meta"]["total"], 1);

    // Cek filter rentang tanggal created_from & created_to
    let res_date = app
        .oneshot(
            Request::builder()
                .uri(format!(
                    "/api/tickets?search={tag}&created_from=2024-01-01&created_to=2024-01-31"
                ))
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let json_date = response_json(res_date).await;
    assert_eq!(json_date["meta"]["total"], 1);
    assert_eq!(json_date["data"][0]["id"], t1_id.to_string());
}

#[tokio::test]
async fn test_index_ticket_sorting_and_invalid_params_return_422() {
    let (state, app) = setup_test_app().await;

    let (_emp, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    // Invalid sort_by -> 422
    let res_bad_sort = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?sort_by=password")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad_sort.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response_json(res_bad_sort).await["errors"]["sort_by"][0],
        "Kolom sort_by tidak valid."
    );

    // Buat 2 tiket dengan priority_id 3 dan 1, lalu test sort_by=priority_id&sort_dir=asc
    for prio in [3, 1] {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("Prio {prio}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": prio
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CREATED);
    }

    let res_sorted = app
        .oneshot(
            Request::builder()
                .uri("/api/tickets?sort_by=priority_id&sort_dir=asc")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_sorted.status(), StatusCode::OK);
    let json_sorted = response_json(res_sorted).await;
    assert_eq!(json_sorted["data"][0]["priority"]["id"], 1);
    assert_eq!(json_sorted["data"][1]["priority"]["id"], 3);
}

#[tokio::test]
async fn test_index_ticket_pagination_meta_structure_and_per_page_clamping() {
    let (state, app) = setup_test_app().await;

    let (_emp, token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;

    for i in 1..=5 {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("Page Ticket {i}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 2
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CREATED);
    }

    // Halaman 1 (per_page=2): meta tepat 6 key tanpa links, from=1, to=2
    let res_p1 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?per_page=2&page=1")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_p1.status(), StatusCode::OK);
    let json_p1 = response_json(res_p1).await;
    let meta_p1 = json_p1["meta"].as_object().unwrap();
    assert_eq!(meta_p1.len(), 6);
    assert!(!meta_p1.contains_key("links"));
    assert_eq!(meta_p1["current_page"], 1);
    assert_eq!(meta_p1["per_page"], 2);
    assert_eq!(meta_p1["total"], 5);
    assert_eq!(meta_p1["last_page"], 3);
    assert_eq!(meta_p1["from"], 1);
    assert_eq!(meta_p1["to"], 2);

    // Pastikan struktur item list ringkas (tidak ada description / reporter.department)
    let first_item = &json_p1["data"][0];
    assert!(first_item.get("description").is_none());
    assert!(first_item["reporter"].get("department").is_none());

    // Halaman 3 (1 item tersisa): from=5, to=5
    let res_p3 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?per_page=2&page=3")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let json_p3 = response_json(res_p3).await;
    assert_eq!(json_p3["data"].as_array().unwrap().len(), 1);
    assert_eq!(json_p3["meta"]["from"], 5);
    assert_eq!(json_p3["meta"]["to"], 5);

    // Halaman melebihi total: data kosong, from=null, to=null
    let res_p10 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets?per_page=2&page=10")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let json_p10 = response_json(res_p10).await;
    assert_eq!(json_p10["data"].as_array().unwrap().len(), 0);
    assert!(json_p10["meta"]["from"].is_null());
    assert!(json_p10["meta"]["to"].is_null());

    // per_page=500 di-clamp maksimal 100
    let res_clamp = app
        .oneshot(
            Request::builder()
                .uri("/api/tickets?per_page=500")
                .method("GET")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response_json(res_clamp).await["meta"]["per_page"], 100);
}

#[tokio::test]
async fn test_transition_unauthenticated_and_must_change_password() {
    let (state, app) = setup_test_app().await;

    let res_unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{}/status", Uuid::now_v7()))
                .method("POST")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_unauth.status(), StatusCode::UNAUTHORIZED);

    let (_tech, token, _) =
        insert_test_user(&state.pool, RoleName::Technician, true, UserStatus::Active).await;

    let res_pwd = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{}/status", Uuid::now_v7()))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_pwd.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_transition_policy_and_illegal_transitions_return_403_404_422() {
    let (state, app) = setup_test_app().await;

    let (_emp_a, emp_a_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_emp_b, emp_b_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (tech_a, _tech_a_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (_tech_b, tech_b_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (_mgr, mgr_token, _) =
        insert_test_user(&state.pool, RoleName::Manager, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_a_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Test Transition Rules",
                        "description": "Desc",
                        "category_id": 1,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let ticket_id: Uuid = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // 1. Employee B mencoba ubah status tiket Employee A -> 404 Not Found
    let res_other_emp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_b_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_other_emp.status(), StatusCode::NOT_FOUND);

    // 2. status_id tidak valid (99) -> 422
    let res_bad_status = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 99 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad_status.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response_json(res_bad_status).await["errors"]["status_id"][0],
        "Status yang dipilih tidak valid."
    );

    // 3. expected_status_id tidak valid (99) -> 422
    let res_bad_expected = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "status_id": 3, "expected_status_id": 99 }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad_expected.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response_json(res_bad_expected).await["errors"]["expected_status_id"][0],
        "Expected status yang dipilih tidak valid."
    );

    // 4. Same status (OPEN -> OPEN) -> 422
    let res_same = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 1 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_same.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 5. OPEN -> ASSIGNED via /status ditolak 422 ("... melalui endpoint ini.")
    let res_assigned = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 2 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_assigned.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        response_json(res_assigned).await["errors"]["status_id"][0]
            .as_str()
            .unwrap()
            .contains("melalui endpoint ini.")
    );

    // 6. Manager mencoba OPEN -> IN_PROGRESS tanpa teknisi -> 422
    let res_no_tech = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_no_tech.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        response_json(res_no_tech).await["errors"]["status_id"][0]
            .as_str()
            .unwrap()
            .contains("belum ada teknisi")
    );

    // 7. Tiket di-assign ke Technician A -> Technician B ditolak 403
    sqlx::query("UPDATE tickets SET status_id = 2, technician_id = $2 WHERE id = $1")
        .bind(ticket_id)
        .bind(tech_a.id)
        .execute(&state.pool)
        .await
        .unwrap();

    let res_tech_b = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {tech_b_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_tech_b.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_transition_expected_status_id_mismatch_returns_409_conflict() {
    let (state, app) = setup_test_app().await;

    let (_emp, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (_tech, tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Test Optimistic Lock 409",
                        "description": "Desc",
                        "category_id": 1,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let ticket_id = response_json(create_res).await["data"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Tiket masih OPEN (1), client mengirim expected_status_id = 2 -> 409 Conflict
    let res_conflict = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "status_id": 3,
                        "expected_status_id": 2
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_conflict.status(), StatusCode::CONFLICT);
    let json_conflict = response_json(res_conflict).await;
    assert_eq!(json_conflict["success"], false);
    assert_eq!(
        json_conflict["message"],
        "Ticket status has changed since it was loaded. Please refresh and try again."
    );
}

#[tokio::test]
async fn test_transition_full_lifecycle_self_assign_resolve_reopen_close_and_notifications() {
    let (state, app) = setup_test_app().await;

    let (emp, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (tech, tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (mgr, mgr_token, _) =
        insert_test_user(&state.pool, RoleName::Manager, false, UserStatus::Active).await;

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tickets")
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Server Down",
                        "description": "Nginx tidak merespons",
                        "category_id": 3,
                        "priority_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let created_json = response_json(create_res).await;
    let ticket_id: Uuid = created_json["data"]["id"].as_str().unwrap().parse().unwrap();

    // 1. Technician Self-Assign: OPEN (1) -> IN_PROGRESS (3)
    let res_self_assign = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "status_id": 3,
                        "expected_status_id": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_self_assign.status(), StatusCode::OK);
    let json_self = response_json(res_self_assign).await;
    assert_eq!(json_self["message"], "Status updated successfully.");
    assert_eq!(json_self["data"]["status"]["name"], "IN_PROGRESS");
    assert_eq!(json_self["data"]["technician"]["id"], tech.id.to_string());

    let self_assign_notif = sqlx::query!(
        "SELECT type, data FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2",
        emp.id,
        ticket_id.to_string()
    )
    .fetch_one(&state.pool)
    .await
    .expect("Notifikasi self-assign untuk reporter harus ada");
    assert_eq!(self_assign_notif.r#type, "TICKET_SELF_ASSIGNED");
    assert_eq!(
        self_assign_notif.data["url"],
        format!("/tickets/{ticket_id}")
    );

    // 2. Technician Resolve: IN_PROGRESS (3) -> RESOLVED (4) dengan note
    let res_resolve = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "status_id": 4,
                        "note": "Service Nginx sudah direstart",
                        "expected_status_id": 3
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_resolve.status(), StatusCode::OK);
    let json_resolve = response_json(res_resolve).await;
    assert_eq!(json_resolve["data"]["status"]["name"], "RESOLVED");
    assert!(json_resolve["data"]["resolved_at"].is_string());
    assert_eq!(json_resolve["data"]["sla_status"], "on_track");
    assert_eq!(json_resolve["data"]["comments_count"], 1);

    let resolve_notif = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_RESOLVED'",
        emp.id,
        ticket_id.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(resolve_notif.is_some());

    // 3. Employee Reopen: RESOLVED (4) -> IN_PROGRESS (3)
    let res_reopen = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "status_id": 3,
                        "note": "Masih error 502"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_reopen.status(), StatusCode::OK);
    let json_reopen = response_json(res_reopen).await;
    assert_eq!(json_reopen["data"]["status"]["name"], "IN_PROGRESS");
    assert!(json_reopen["data"]["resolved_at"].is_null());

    // Reopen harus mengirim notifikasi ke Technician DAN active Manager (bukan Employee actor)
    let reopen_tech = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_REOPENED'",
        tech.id,
        ticket_id.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(reopen_tech.is_some());

    let reopen_mgr = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_REOPENED'",
        mgr.id,
        ticket_id.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(reopen_mgr.is_some());

    let reopen_emp = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_REOPENED'",
        emp.id,
        ticket_id.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(reopen_emp.is_none());

    // 4. Technician Resolve lagi -> Employee Close (RESOLVED -> CLOSED)
    let res_resolve2 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {tech_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 4 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_resolve2.status(), StatusCode::OK);

    let res_close = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 5 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_close.status(), StatusCode::OK);
    let json_close = response_json(res_close).await;
    assert_eq!(json_close["data"]["status"]["name"], "CLOSED");
    assert!(json_close["data"]["closed_at"].is_string());
    assert_eq!(json_close["data"]["available_actions"], json!([]));

    let close_notif = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_CLOSED'",
        tech.id,
        ticket_id.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(close_notif.is_some());

    // 5. Tiket CLOSED tidak bisa ditransisikan lagi oleh siapa pun (termasuk Manager) -> 422
    let res_from_closed = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{ticket_id}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 3 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_from_closed.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_transition_cancel_requires_note_and_unassign_releases_technician() {
    let (state, app) = setup_test_app().await;

    let (emp, emp_token, _) =
        insert_test_user(&state.pool, RoleName::Employee, false, UserStatus::Active).await;
    let (tech, _tech_token, _) =
        insert_test_user(&state.pool, RoleName::Technician, false, UserStatus::Active).await;
    let (_mgr, mgr_token, _) =
        insert_test_user(&state.pool, RoleName::Manager, false, UserStatus::Active).await;

    // Buat 2 tiket, set keduanya ASSIGNED ke tech
    let mut ticket_ids = Vec::new();
    for i in 1..=2 {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tickets")
                    .method("POST")
                    .header(header::AUTHORIZATION, format!("Bearer {emp_token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("Cancel/Unassign {i}"),
                            "description": "Desc",
                            "category_id": 1,
                            "priority_id": 2
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let tid: Uuid = response_json(r).await["data"]["id"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap();
        sqlx::query("UPDATE tickets SET status_id = 2, technician_id = $2 WHERE id = $1")
            .bind(tid)
            .bind(tech.id)
            .execute(&state.pool)
            .await
            .unwrap();
        ticket_ids.push(tid);
    }

    let cancel_tid = ticket_ids[0];
    let unassign_tid = ticket_ids[1];

    // 1. Cancel tanpa note / spasi kosong -> 422
    let res_cancel_empty = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{cancel_tid}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "status_id": 5, "note": "   " }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_cancel_empty.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        response_json(res_cancel_empty).await["errors"]["status_id"][0]
            .as_str()
            .unwrap()
            .contains("tanpa alasan")
    );

    // 2. Cancel dengan note valid -> 200 OK, notifikasi dikirim ke reporter dan teknisi
    let res_cancel_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{cancel_tid}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "status_id": 5, "note": "Tiket duplikat" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_cancel_ok.status(), StatusCode::OK);
    let json_cancel = response_json(res_cancel_ok).await;
    assert_eq!(json_cancel["data"]["status"]["name"], "CLOSED");
    assert_eq!(json_cancel["data"]["comments_count"], 1);

    let cancel_emp = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_CANCELLED'",
        emp.id,
        cancel_tid.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(cancel_emp.is_some());

    let cancel_tech = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_CANCELLED'",
        tech.id,
        cancel_tid.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(cancel_tech.is_some());

    // 3. Unassign via /status: ASSIGNED (2) -> OPEN (1) -> technician_id jadi null, notif ke old tech
    let res_unassign = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/tickets/{unassign_tid}/status"))
                .method("POST")
                .header(header::AUTHORIZATION, format!("Bearer {mgr_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "status_id": 1 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_unassign.status(), StatusCode::OK);
    let json_unassign = response_json(res_unassign).await;
    assert_eq!(json_unassign["data"]["status"]["name"], "OPEN");
    assert!(json_unassign["data"]["technician"].is_null());

    let unassign_notif = sqlx::query!(
        "SELECT type FROM notifications WHERE user_id = $1 AND data->>'ticket_id' = $2 AND type = 'TICKET_UNASSIGNED'",
        tech.id,
        unassign_tid.to_string()
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert!(unassign_notif.is_some());

    let unassign_history = sqlx::query!(
        "SELECT old_value, new_value FROM ticket_histories WHERE ticket_id = $1 AND field_change = 'technician_id'",
        unassign_tid
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(unassign_history.old_value, Some(tech.full_name));
    assert_eq!(unassign_history.new_value, None);
}
