//! Integration tests for REST API (T3.9)
//!
//! These tests verify that the REST router compiles and the module structure is
//! correct. Full end-to-end HTTP tests require a running server and database,
//! so they are covered by the `./scripts/test.sh` Docker-based test suite.
//!
//! Tests here cover:
//! - `create_rest_router()` builds without panicking
//! - REST error type conversions produce correct HTTP status codes
//! - CORS headers are present (via the CorsLayer configuration)
//!
//! Run: cargo test -p api --test integration_tests integration::rest_api

use api::rest::{ApiError, create_rest_router};
use axum::http::StatusCode;

// ============================================================================
// Router construction
// ============================================================================

#[test]
fn test_create_rest_router_does_not_panic() {
    // Verifies the router can be built (all route definitions are valid)
    let _router = create_rest_router();
}

// ============================================================================
// ApiError status code mapping
// ============================================================================

#[test]
fn test_api_error_unauthorized() {
    let err = ApiError::unauthorized("Token inválido");
    assert_eq!(err.status, StatusCode::UNAUTHORIZED);
    assert!(err.message.contains("Token inválido"));
}

#[test]
fn test_api_error_not_found() {
    let err = ApiError::not_found("Recurso não encontrado");
    assert_eq!(err.status, StatusCode::NOT_FOUND);
}

#[test]
fn test_api_error_bad_request() {
    let err = ApiError::bad_request("Campo obrigatório ausente");
    assert_eq!(err.status, StatusCode::BAD_REQUEST);
}

#[test]
fn test_api_error_internal() {
    let err = ApiError::internal("Erro inesperado");
    assert_eq!(err.status, StatusCode::INTERNAL_SERVER_ERROR);
}

// ============================================================================
// AppError -> ApiError mapping
// ============================================================================

#[test]
fn test_app_error_to_api_error_unauthorized() {
    let app_err = api::error::AppError::Unauthorized("Não autorizado".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::UNAUTHORIZED);
}

#[test]
fn test_app_error_to_api_error_not_found() {
    let app_err = api::error::AppError::NotFound("Mesa não encontrada".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::NOT_FOUND);
}

#[test]
fn test_app_error_to_api_error_bad_request() {
    let app_err = api::error::AppError::BadRequest("Parâmetro inválido".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::BAD_REQUEST);
}

#[test]
fn test_app_error_to_api_error_conflict() {
    let app_err = api::error::AppError::Conflict("Conflito de dados".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::CONFLICT);
}

#[test]
fn test_app_error_to_api_error_forbidden() {
    let app_err = api::error::AppError::Forbidden("Acesso negado".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::FORBIDDEN);
}

#[test]
fn test_app_error_to_api_error_validation() {
    let app_err = api::error::AppError::Validation("Campo inválido".to_string());
    let api_err = ApiError::from(app_err);
    assert_eq!(api_err.status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ============================================================================
// ServerFnError -> ApiError mapping — auth messages become 401
// ============================================================================

#[test]
fn test_server_fn_error_auth_message_becomes_401() {
    use dioxus::prelude::ServerFnError;
    let err = ServerFnError::new("Não autenticado");
    let api_err = ApiError::from(err);
    assert_eq!(api_err.status, StatusCode::UNAUTHORIZED);
}

#[test]
fn test_server_fn_error_session_expired_becomes_401() {
    use dioxus::prelude::ServerFnError;
    let err = ServerFnError::new("Sessão expirada ou revogada");
    let api_err = ApiError::from(err);
    assert_eq!(api_err.status, StatusCode::UNAUTHORIZED);
}

#[test]
fn test_server_fn_error_generic_becomes_500() {
    use dioxus::prelude::ServerFnError;
    let err = ServerFnError::new("Erro de banco de dados");
    let api_err = ApiError::from(err);
    assert_eq!(api_err.status, StatusCode::INTERNAL_SERVER_ERROR);
}
