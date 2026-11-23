use bantuit::application::dtos::{
    CreateDepartmentRequest, CreateTicketCategoryRequest, CreateTicketPriorityRequest,
    CreateTicketRequest, LoginRequest, UpdateDepartmentRequest, UpdatePasswordRequest,
    UpdateProfileRequest, UpdateTicketCategoryRequest, UpdateTicketPriorityRequest,
};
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

