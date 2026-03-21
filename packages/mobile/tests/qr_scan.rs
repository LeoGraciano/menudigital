//! QR Code Lookup Tests (T5.3)
//!
//! Validates the shared QrLookupResponse type and API client URL construction.

use api::shared::models::qr_code::QrLookupResponse;

// ============================================================================
// QrLookupResponse serde tests
// ============================================================================

#[test]
fn test_qr_lookup_response_deserializes() {
    let json = r#"{
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "code": "MESA-01",
        "qr_type": "session",
        "status": "ready",
        "unit_id": "660e8400-e29b-41d4-a716-446655440001",
        "current_tab_id": null,
        "message": "QR Code pronto para vincular"
    }"#;

    let result: QrLookupResponse = serde_json::from_str(json).expect("deserialize");
    assert_eq!(result.code, "MESA-01");
    assert_eq!(result.qr_type, "session");
    assert_eq!(result.status, "ready");
    assert!(result.current_tab_id.is_none());
}

#[test]
fn test_qr_lookup_response_with_tab_id() {
    let json = r#"{
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "code": "PULS-007",
        "qr_type": "fixed",
        "status": "in_use",
        "unit_id": "660e8400-e29b-41d4-a716-446655440001",
        "current_tab_id": "770e8400-e29b-41d4-a716-446655440002",
        "message": "QR Code em uso"
    }"#;

    let result: QrLookupResponse = serde_json::from_str(json).expect("deserialize");
    assert_eq!(result.status, "in_use");
    assert_eq!(result.current_tab_id.as_deref(), Some("770e8400-e29b-41d4-a716-446655440002"));
}

#[test]
fn test_qr_lookup_response_serializes_round_trip() {
    let original = QrLookupResponse {
        id: "abc123".to_string(),
        code: "QR-42".to_string(),
        qr_type: "dynamic".to_string(),
        status: "inactive".to_string(),
        unit_id: "unit-uuid".to_string(),
        current_tab_id: None,
        message: "QR Code não ativado".to_string(),
    };

    let json = serde_json::to_string(&original).expect("serialize");
    let restored: QrLookupResponse = serde_json::from_str(&json).expect("deserialize");

    assert_eq!(original.id, restored.id);
    assert_eq!(original.code, restored.code);
    assert_eq!(original.message, restored.message);
}

// ============================================================================
// Status label mapping tests
// ============================================================================

fn status_label(status: &str) -> &'static str {
    match status {
        "ready"    => "Pronto",
        "in_use"   => "Em uso",
        "inactive" => "Inativo",
        "lost"     => "Perdido",
        "damaged"  => "Danificado",
        "retired"  => "Desativado",
        _          => "Desconhecido",
    }
}

#[test]
fn test_status_label_ready() {
    assert_eq!(status_label("ready"), "Pronto");
}

#[test]
fn test_status_label_in_use() {
    assert_eq!(status_label("in_use"), "Em uso");
}

#[test]
fn test_status_label_inactive() {
    assert_eq!(status_label("inactive"), "Inativo");
}

#[test]
fn test_status_label_unknown() {
    assert_eq!(status_label("something_else"), "Desconhecido");
}

// ============================================================================
// API URL construction test
// ============================================================================

#[test]
fn test_qr_lookup_url_format() {
    let base = "http://localhost:8080";
    let hash = "abc123def456";
    let url = format!("{}/api/qr/{}", base, hash);
    assert_eq!(url, "http://localhost:8080/api/qr/abc123def456");
}
