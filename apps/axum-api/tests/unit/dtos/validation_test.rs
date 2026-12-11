use bantuit::application::dtos::{
    CreateDepartmentRequest, CreateTicketCategoryRequest, CreateTicketPriorityRequest,
    CreateTicketRequest, IndexTicketQuery, LoginRequest, TicketStatusRequest,
    UpdateDepartmentRequest, UpdatePasswordRequest, UpdateProfileRequest,
    UpdateTicketCategoryRequest, UpdateTicketPriorityRequest, UpdateTicketRequest,
};
use serde_json::json;
use validator::Validate;

#[test]
fn test_login_request_validation_success() {
    let req = LoginRequest {
        email: "admin@jarvisops.test".to_string(),
        password: "SecretPassword123".to_string(),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_login_request_validation_fails_on_empty_fields() {
    let empty_email = LoginRequest {
        email: "".to_string(),
        password: "SecretPassword123".to_string(),
    };
    assert!(empty_email.validate().is_err());

    let empty_pass = LoginRequest {
        email: "admin@jarvisops.test".to_string(),
        password: "".to_string(),
    };
    assert!(empty_pass.validate().is_err());
}

#[test]
fn test_login_request_validation_fails_on_invalid_email_format() {
    let invalid_email = LoginRequest {
        email: "not-a-valid-email".to_string(),
        password: "SecretPassword123".to_string(),
    };
    let result = invalid_email.validate();
    assert!(result.is_err());
}

#[test]
fn test_update_password_request_validation_success() {
    let req = UpdatePasswordRequest {
        current_password: "OldPassword123".to_string(),
        password: "NewPassword123".to_string(),
        password_confirmation: "NewPassword123".to_string(),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_update_password_request_fails_on_short_password() {
    let short_req = UpdatePasswordRequest {
        current_password: "OldPassword123".to_string(),
        password: "Pass1".to_string(), // < 8 karakter
        password_confirmation: "Pass1".to_string(),
    };
    assert!(short_req.validate().is_err());
}

#[test]
fn test_update_password_request_fails_on_missing_letters_or_numbers() {
    // Hanya angka (tidak ada huruf)
    let no_letters = UpdatePasswordRequest {
        current_password: "OldPassword123".to_string(),
        password: "1234567890".to_string(),
        password_confirmation: "1234567890".to_string(),
    };
    assert!(no_letters.validate().is_err());

    // Hanya huruf (tidak ada angka)
    let no_numbers = UpdatePasswordRequest {
        current_password: "OldPassword123".to_string(),
        password: "PasswordRahasia".to_string(),
        password_confirmation: "PasswordRahasia".to_string(),
    };
    assert!(no_numbers.validate().is_err());
}

#[test]
fn test_update_password_request_fails_on_confirmation_mismatch() {
    let mismatch_req = UpdatePasswordRequest {
        current_password: "OldPassword123".to_string(),
        password: "NewPassword123".to_string(),
        password_confirmation: "DifferentPassword123".to_string(),
    };
    assert!(mismatch_req.validate().is_err());
}

#[test]
fn test_update_profile_request_validation_success() {
    let req = UpdateProfileRequest {
        full_name: "Budi Santoso".to_string(),
        phone: Some("08123456789".to_string()),
    };
    assert!(req.validate().is_ok());

    let req_no_phone = UpdateProfileRequest {
        full_name: "Budi Santoso".to_string(),
        phone: None,
    };
    assert!(req_no_phone.validate().is_ok());
}

#[test]
fn test_update_profile_request_fails_on_empty_or_excessive_name() {
    let empty_name = UpdateProfileRequest {
        full_name: "".to_string(),
        phone: Some("08123456789".to_string()),
    };
    assert!(empty_name.validate().is_err());

    let long_name = UpdateProfileRequest {
        full_name: "A".repeat(256),
        phone: Some("08123456789".to_string()),
    };
    assert!(long_name.validate().is_err());
}

#[test]
fn test_update_profile_request_fails_on_excessive_phone_length() {
    let long_phone = UpdateProfileRequest {
        full_name: "Budi Santoso".to_string(),
        phone: Some("0812345678901234567890".to_string()), // > 20 karakter
    };
    assert!(long_phone.validate().is_err());
}

#[test]
fn test_create_ticket_category_request_validation_success() {
    let req = CreateTicketCategoryRequest {
        name: "Hardware".to_string(),
        description: Some("Kategori hardware".to_string()),
        parent_id: None,
    };
    assert!(req.validate().is_ok());

    let req_with_parent = CreateTicketCategoryRequest {
        name: "Laptop".to_string(),
        description: None,
        parent_id: Some(1),
    };
    assert!(req_with_parent.validate().is_ok());
}

#[test]
fn test_create_ticket_category_request_fails_on_empty_name() {
    let req = CreateTicketCategoryRequest {
        name: "".to_string(),
        description: None,
        parent_id: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_ticket_category_request_fails_on_name_exceeding_100_chars() {
    let req = CreateTicketCategoryRequest {
        name: "A".repeat(101),
        description: None,
        parent_id: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_ticket_category_request_fails_on_description_exceeding_500_chars() {
    let req = CreateTicketCategoryRequest {
        name: "Hardware".to_string(),
        description: Some("D".repeat(501)),
        parent_id: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("description"));
}

#[test]
fn test_update_ticket_category_request_validation_success() {
    let req = UpdateTicketCategoryRequest {
        name: "Software & OS".to_string(),
        description: Some("Operating systems and software licenses".to_string()),
        parent_id: Some(2),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_update_ticket_category_request_fails_on_empty_or_excessive_fields() {
    let empty_name = UpdateTicketCategoryRequest {
        name: "".to_string(),
        description: None,
        parent_id: None,
    };
    assert!(empty_name.validate().is_err());

    let long_desc = UpdateTicketCategoryRequest {
        name: "Valid Name".to_string(),
        description: Some("X".repeat(501)),
        parent_id: None,
    };
    assert!(long_desc.validate().is_err());
}

#[test]
fn test_create_ticket_priority_request_validation_success() {
    let req = CreateTicketPriorityRequest {
        name: "Critical".to_string(),
        level: 4,
        sla_minutes: 120,
        description: Some("Masalah sistem padam total".to_string()),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_create_ticket_priority_request_fails_on_empty_name() {
    let req = CreateTicketPriorityRequest {
        name: "   ".to_string(),
        level: 1,
        sla_minutes: 60,
        description: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_ticket_priority_request_fails_on_name_exceeding_50_chars() {
    let req = CreateTicketPriorityRequest {
        name: "P".repeat(51),
        level: 1,
        sla_minutes: 60,
        description: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_ticket_priority_request_fails_on_invalid_level_and_sla() {
    let req_zero_level = CreateTicketPriorityRequest {
        name: "Normal".to_string(),
        level: 0,
        sla_minutes: 120,
        description: None,
    };
    assert!(req_zero_level.validate().is_err());

    let req_zero_sla = CreateTicketPriorityRequest {
        name: "Normal".to_string(),
        level: 1,
        sla_minutes: 0,
        description: None,
    };
    assert!(req_zero_sla.validate().is_err());
}

#[test]
fn test_create_ticket_priority_request_fails_on_description_exceeding_500_chars() {
    let req = CreateTicketPriorityRequest {
        name: "High".to_string(),
        level: 3,
        sla_minutes: 240,
        description: Some("D".repeat(501)),
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("description"));
}

#[test]
fn test_update_ticket_priority_request_validation_success() {
    let req = UpdateTicketPriorityRequest {
        name: "Urgent".to_string(),
        level: 5,
        sla_minutes: 30,
        description: Some("Butuh tanggapan segera".to_string()),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_update_ticket_priority_request_fails_on_empty_or_excessive_fields() {
    let empty_name = UpdateTicketPriorityRequest {
        name: "".to_string(),
        level: 1,
        sla_minutes: 60,
        description: None,
    };
    assert!(empty_name.validate().is_err());

    let zero_sla = UpdateTicketPriorityRequest {
        name: "Valid Priority".to_string(),
        level: 1,
        sla_minutes: 0,
        description: None,
    };
    assert!(zero_sla.validate().is_err());

    let long_desc = UpdateTicketPriorityRequest {
        name: "Valid Priority".to_string(),
        level: 1,
        sla_minutes: 60,
        description: Some("Z".repeat(501)),
    };
    assert!(long_desc.validate().is_err());
}

#[test]
fn test_create_department_request_validation_success() {
    let req = CreateDepartmentRequest {
        name: "Human Resources".to_string(),
        description: Some("Divisi Sumber Daya Manusia".to_string()),
    };
    assert!(req.validate().is_ok());

    let req_minimal = CreateDepartmentRequest {
        name: "Finance".to_string(),
        description: None,
    };
    assert!(req_minimal.validate().is_ok());
}

#[test]
fn test_create_department_request_fails_on_empty_name() {
    let req = CreateDepartmentRequest {
        name: "   ".to_string(),
        description: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_department_request_fails_on_name_exceeding_100_chars() {
    let req = CreateDepartmentRequest {
        name: "D".repeat(101),
        description: None,
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("name"));
}

#[test]
fn test_create_department_request_fails_on_description_exceeding_500_chars() {
    let req = CreateDepartmentRequest {
        name: "Operations".to_string(),
        description: Some("O".repeat(501)),
    };
    let result = req.validate();
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.field_errors().contains_key("description"));
}

#[test]
fn test_update_department_request_validation_success() {
    let req = UpdateDepartmentRequest {
        name: "Legal & Compliance".to_string(),
        description: Some("Departemen Hukum dan Kepatuhan".to_string()),
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_update_department_request_fails_on_empty_or_excessive_fields() {
    let empty_name = UpdateDepartmentRequest {
        name: "".to_string(),
        description: None,
    };
    assert!(empty_name.validate().is_err());

    let long_name = UpdateDepartmentRequest {
        name: "L".repeat(101),
        description: None,
    };
    assert!(long_name.validate().is_err());

    let long_desc = UpdateDepartmentRequest {
        name: "Valid Dept".to_string(),
        description: Some("K".repeat(501)),
    };
    assert!(long_desc.validate().is_err());
}

#[test]
fn test_create_ticket_request_validation_success() {
    let req = CreateTicketRequest {
        title: "Laptop mati total".to_string(),
        description: "Tidak bisa dinyalakan setelah update".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(req.validate().is_ok());
}

#[test]
fn test_create_ticket_request_fails_on_empty_or_whitespace_title() {
    let empty_title = CreateTicketRequest {
        title: "".to_string(),
        description: "Valid description".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(empty_title.validate().is_err());

    let spaces_title = CreateTicketRequest {
        title: "   \t\n  ".to_string(),
        description: "Valid description".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(spaces_title.validate().is_err());
}

#[test]
fn test_create_ticket_request_fails_on_title_exceeding_200_chars() {
    let long_title = CreateTicketRequest {
        title: "T".repeat(201),
        description: "Valid description".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(long_title.validate().is_err());
}

#[test]
fn test_create_ticket_request_fails_on_empty_or_whitespace_description() {
    let empty_desc = CreateTicketRequest {
        title: "Valid Title".to_string(),
        description: "".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(empty_desc.validate().is_err());

    let spaces_desc = CreateTicketRequest {
        title: "Valid Title".to_string(),
        description: "   \n\t  ".to_string(),
        category_id: 1,
        priority_id: 1,
        asset_id: None,
    };
    assert!(spaces_desc.validate().is_err());
}

#[test]
fn test_update_ticket_request_partial_validation_success() {
    let empty_payload: UpdateTicketRequest = serde_json::from_value(json!({})).unwrap();
    assert!(empty_payload.validate().is_ok());

    let title_only: UpdateTicketRequest =
        serde_json::from_value(json!({ "title": "Judul baru" })).unwrap();
    assert!(title_only.validate().is_ok());

    let full_allowed: UpdateTicketRequest = serde_json::from_value(json!({
        "title": "Judul diperbarui",
        "description": "Deskripsi diperbarui",
        "category_id": 2
    }))
    .unwrap();
    assert!(full_allowed.validate().is_ok());
}

#[test]
fn test_update_ticket_request_fails_on_invalid_title_or_description() {
    let empty_title: UpdateTicketRequest =
        serde_json::from_value(json!({ "title": "   " })).unwrap();
    let err_empty = empty_title.validate().unwrap_err();
    assert!(err_empty.field_errors().contains_key("title"));

    let long_title: UpdateTicketRequest =
        serde_json::from_value(json!({ "title": "X".repeat(201) })).unwrap();
    let err_long = long_title.validate().unwrap_err();
    assert!(err_long.field_errors().contains_key("title"));

    let empty_desc: UpdateTicketRequest =
        serde_json::from_value(json!({ "description": "  \t " })).unwrap();
    let err_desc = empty_desc.validate().unwrap_err();
    assert!(err_desc.field_errors().contains_key("description"));
}

#[test]
fn test_update_ticket_request_prohibited_fields_rejected_including_null() {
    let prohibited_cases = vec![
        ("status_id", json!(3), "Status tiket tidak dapat diubah lewat update umum."),
        ("technician_id", json!(999), "Teknisi tiket tidak dapat diubah lewat update umum."),
        ("reporter_id", json!("some-uuid"), "Pelapor tiket tidak dapat diubah."),
        ("ticket_number", json!("TCK-9999"), "Nomor tiket tidak dapat diubah."),
        ("sla_duration_minutes", json!(120), "Durasi SLA tidak dapat diubah."),
        ("sla_deadline", json!("2026-12-01T00:00:00Z"), "Batas waktu SLA tidak dapat diubah."),
        ("sla_breached", json!(true), "Status SLA tidak dapat diubah."),
        ("sla_breached_at", json!("2026-12-01T00:00:00Z"), "Waktu Breach SLA tidak dapat diubah."),
        ("resolved_at", json!("2026-12-01T00:00:00Z"), "Waktu resolusi tidak dapat diubah."),
        ("closed_at", json!("2026-12-01T00:00:00Z"), "Waktu penutupan tidak dapat diubah."),
        ("department_id", json!(1), "Departemen tidak dapat diubah."),
    ];

    for (field, val, expected_msg) in prohibited_cases {
        // 1. Kirim nilai biasa
        let req: UpdateTicketRequest =
            serde_json::from_value(json!({ field: val })).expect("Deserialisasi harus berhasil");
        let err = req.validate().expect_err(&format!("Field {field} harus ditolak"));
        let field_errs = err.field_errors();
        assert!(field_errs.contains_key(field), "Harus ada error di field {field}");
        assert_eq!(
            field_errs[field][0].message.as_deref(),
            Some(expected_msg),
            "Pesan error untuk {field} tidak sesuai"
        );

        // 2. Kirim nilai null eksplisit -> tetap harus ditolak!
        let req_null: UpdateTicketRequest =
            serde_json::from_value(json!({ field: null })).expect("Deserialisasi null harus berhasil");
        let err_null = req_null
            .validate()
            .expect_err(&format!("Field {field}: null juga harus ditolak"));
        assert!(err_null.field_errors().contains_key(field));
    }
}

#[test]
fn test_index_ticket_query_validation_and_helpers_success() {
    // Query kosong dan string kosong harus terkonversi menjadi None dan valid
    let empty_q: IndexTicketQuery = serde_json::from_value(json!({
        "search": "   ",
        "status_id": "",
        "per_page": ""
    }))
    .unwrap();
    assert!(empty_q.validate().is_ok());
    assert!(empty_q.search.is_none());
    assert!(empty_q.status_id.is_none());
    assert_eq!(empty_q.page_or_default(), 1);
    assert_eq!(empty_q.per_page_clamped(), 10);

    let tech_uuid = uuid::Uuid::new_v4().to_string();
    let valid_q: IndexTicketQuery = serde_json::from_value(json!({
        "status_id": "1,4",
        "priority_id": "1,2,3",
        "category_id": "2",
        "technician_id": tech_uuid,
        "sla_status": "breached",
        "created_from": "2024-01-01",
        "created_to": "2024-01-31",
        "sort_by": "sla_deadline",
        "sort_dir": "asc",
        "page": "2",
        "per_page": "500"
    }))
    .unwrap();
    assert!(valid_q.validate().is_ok());
    assert_eq!(IndexTicketQuery::parse_ids(&valid_q.status_id), vec![1, 4]);
    assert_eq!(valid_q.page_or_default(), 2);
    assert_eq!(valid_q.per_page_clamped(), 100);

    let unassigned_q: IndexTicketQuery =
        serde_json::from_value(json!({ "technician_id": "unassigned" })).unwrap();
    assert!(unassigned_q.validate().is_ok());
}

#[test]
fn test_index_ticket_query_validation_fails_on_invalid_params() {
    let invalid_cases = vec![
        ("status_id", "1,abc", "Filter status tidak valid."),
        ("priority_id", "0", "Filter prioritas tidak valid."),
        ("category_id", "1,,2", "Filter kategori tidak valid."),
        ("technician_id", "123", "Filter teknisi tidak valid."),
        ("reporter_id", "not-uuid", "Filter pelapor tidak valid."),
        ("department_id", "0", "Filter departemen tidak valid."),
        ("asset_id", "bad-uuid", "Filter aset tidak valid."),
        ("sla_status", "late", "Filter SLA tidak valid."),
        ("created_from", "2024-02-30", "Tanggal awal tidak valid."),
        ("created_to", "01-01-2024", "Tanggal akhir tidak valid."),
        ("sort_by", "password", "Kolom sort_by tidak valid."),
        ("sort_dir", "up", "Arah pengurutan tidak valid."),
        ("page", "0", "Halaman minimal 1."),
        ("page", "abc", "Halaman harus berupa angka."),
        ("per_page", "0", "Per halaman minimal 1."),
        ("per_page", "xyz", "Per halaman harus berupa angka."),
    ];

    for (field, val, expected_msg) in invalid_cases {
        let q: IndexTicketQuery = serde_json::from_value(json!({ field: val })).unwrap();
        let err = q
            .validate()
            .expect_err(&format!("Query {field}={val} harus ditolak"));
        let errs = err.field_errors();
        assert!(errs.contains_key(field), "Harus ada error di field {field}");
        assert_eq!(errs[field][0].message.as_deref(), Some(expected_msg));
    }
}

#[test]
fn test_ticket_status_request_validation_success() {
    let req = TicketStatusRequest {
        status_id: 3,
        note: Some("N".repeat(2000)),
        expected_status_id: Some(1),
    };
    assert!(req.validate().is_ok());

    let req_minimal = TicketStatusRequest {
        status_id: 4,
        note: None,
        expected_status_id: None,
    };
    assert!(req_minimal.validate().is_ok());
}

#[test]
fn test_ticket_status_request_fails_on_note_exceeding_2000_chars() {
    let req = TicketStatusRequest {
        status_id: 5,
        note: Some("N".repeat(2001)),
        expected_status_id: None,
    };
    let err = req.validate().unwrap_err();
    assert!(err.field_errors().contains_key("note"));
}




