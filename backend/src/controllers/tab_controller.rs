//! Tab Controller
//!
//! HTTP handlers for tab (comanda) operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use uuid::Uuid;

use crate::middleware::auth::AuthUser;
use crate::models::{
    CloseTabUnpaidRequest, CreateSessionTabRequest, CreateStandaloneTabRequest, MergeTabsRequest,
    SplitItemRequest, SplitTabRequest, TabFilter, TabResponse, TransferItemsRequest,
    TransferRecordResponse, UpdateTabFeesRequest, UpdateTabLocationRequest, UpdateTabStatusRequest,
};
use crate::routes::AppState;
use crate::services::tab_service::{TabError, TabService};
use crate::services::validate_unit_belongs_to_tenant;

// ============================================================================
// Error Handling
// ============================================================================

fn tab_error_to_response(e: TabError) -> impl IntoResponse {
    let (status, message) = match e {
        TabError::NotFound => (StatusCode::NOT_FOUND, e.to_string()),
        TabError::SessionNotFound => (StatusCode::NOT_FOUND, e.to_string()),
        TabError::TableNotFound => (StatusCode::NOT_FOUND, e.to_string()),
        TabError::InvalidStatus(_) => (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        TabError::InvalidTransition(_, _) => (StatusCode::CONFLICT, e.to_string()),
        TabError::AlreadyClosed => (StatusCode::CONFLICT, e.to_string()),
        TabError::CannotMergeSelf => (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        TabError::SourceTabNotOpen => (StatusCode::CONFLICT, e.to_string()),
        TabError::InvalidPassword => (StatusCode::FORBIDDEN, e.to_string()),
        TabError::NotManager => (StatusCode::FORBIDDEN, e.to_string()),
        TabError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    (
        status,
        Json(json!({
            "error": {
                "code": status.as_u16(),
                "message": message
            }
        })),
    )
}

// ============================================================================
// Create Operations
// ============================================================================

/// Create tab in session (restaurant)
/// POST /sessions/:session_id/tabs
pub async fn create_in_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
    Json(req): Json<CreateSessionTabRequest>,
) -> impl IntoResponse {
    // Staff can create tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::create_in_session(&state.pool, tenant_id, session_id, req).await {
        Ok(tab) => (
            StatusCode::CREATED,
            Json(json!({
                "message": "Tab created successfully",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// Create standalone tab (bar/pub)
/// POST /units/:unit_id/tabs
pub async fn create_standalone(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(req): Json<CreateStandaloneTabRequest>,
) -> impl IntoResponse {
    // Staff can create tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    // Validate unit belongs to tenant
    if let Err(e) = validate_unit_belongs_to_tenant(&state.pool, unit_id, tenant_id).await {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": {
                    "code": 403,
                    "message": e.to_string()
                }
            })),
        )
            .into_response();
    }

    match TabService::create_standalone(&state.pool, tenant_id, unit_id, req).await {
        Ok(tab) => (
            StatusCode::CREATED,
            Json(json!({
                "message": "Tab created successfully",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Read Operations
// ============================================================================

/// Get tab by ID
/// GET /tabs/:id
pub async fn get_by_id(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    // Staff can view tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::get_by_id(&state.pool, id, tenant_id).await {
        Ok(Some(tab)) => (
            StatusCode::OK,
            Json(json!({
                "tab": TabResponse::from(tab),
                "orders": [],
                "session": null
            })),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": {
                    "code": 404,
                    "message": "Tab não encontrada"
                }
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// List open tabs by unit
/// GET /units/:unit_id/tabs/open
pub async fn list_open(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filter): Query<TabFilter>,
) -> impl IntoResponse {
    // Staff can view tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    // Validate unit belongs to tenant
    if let Err(e) = validate_unit_belongs_to_tenant(&state.pool, unit_id, tenant_id).await {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": {
                    "code": 403,
                    "message": e.to_string()
                }
            })),
        )
            .into_response();
    }

    match TabService::list_open_by_unit(&state.pool, unit_id, tenant_id, &filter).await {
        Ok((tabs, total)) => {
            let tab_responses: Vec<TabResponse> = tabs.into_iter().map(TabResponse::from).collect();

            (
                StatusCode::OK,
                Json(json!({
                    "tabs": tab_responses,
                    "pagination": {
                        "total": total,
                        "limit": filter.limit.unwrap_or(50),
                        "offset": filter.offset.unwrap_or(0)
                    }
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// List all tabs by unit
/// GET /units/:unit_id/tabs
pub async fn list_by_unit(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filter): Query<TabFilter>,
) -> impl IntoResponse {
    // Manager+ can list all tabs
    if let Err(e) = auth.require_manager() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    // Validate unit belongs to tenant
    if let Err(e) = validate_unit_belongs_to_tenant(&state.pool, unit_id, tenant_id).await {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": {
                    "code": 403,
                    "message": e.to_string()
                }
            })),
        )
            .into_response();
    }

    match TabService::list_by_unit(&state.pool, unit_id, tenant_id, &filter).await {
        Ok((tabs, total)) => {
            let tab_responses: Vec<TabResponse> = tabs.into_iter().map(TabResponse::from).collect();

            (
                StatusCode::OK,
                Json(json!({
                    "tabs": tab_responses,
                    "pagination": {
                        "total": total,
                        "limit": filter.limit.unwrap_or(50),
                        "offset": filter.offset.unwrap_or(0)
                    }
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// List tabs by session
/// GET /sessions/:session_id/tabs
pub async fn list_by_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
) -> impl IntoResponse {
    // Staff can view tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    match TabService::list_by_session(&state.pool, session_id).await {
        Ok(tabs) => {
            let tab_responses: Vec<TabResponse> = tabs.into_iter().map(TabResponse::from).collect();

            (
                StatusCode::OK,
                Json(json!({
                    "session_id": session_id,
                    "tabs": tab_responses
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Status Operations
// ============================================================================

/// Update tab status
/// PATCH /tabs/:id/status
pub async fn update_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTabStatusRequest>,
) -> impl IntoResponse {
    // Cashier+ can update status
    if let Err(e) = auth.require_cashier() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::update_status(&state.pool, id, tenant_id, req).await {
        Ok(tab) => (
            StatusCode::OK,
            Json(json!({
                "message": "Tab status updated",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// Close tab as paid
/// PATCH /tabs/:id/close
pub async fn close_paid(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    // Cashier+ can close tabs
    if let Err(e) = auth.require_cashier() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::close_paid(&state.pool, id, tenant_id).await {
        Ok(tab) => (
            StatusCode::OK,
            Json(json!({
                "message": "Tab closed successfully",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// Close tab without payment (manager only)
/// POST /tabs/:id/close-unpaid
pub async fn close_unpaid(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CloseTabUnpaidRequest>,
) -> impl IntoResponse {
    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    // Service validates manager role and password
    match TabService::close_unpaid(&state.pool, id, tenant_id, auth.user_id, req).await {
        Ok(tab) => (
            StatusCode::OK,
            Json(json!({
                "message": "Tab closed without payment",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Location Operations
// ============================================================================

/// Update tab location
/// PATCH /tabs/:id/location
pub async fn update_location(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTabLocationRequest>,
) -> impl IntoResponse {
    // Staff can update location
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::update_location(&state.pool, id, tenant_id, auth.user_id, req).await {
        Ok((tab, history)) => (
            StatusCode::OK,
            Json(json!({
                "message": "Tab location updated",
                "tab": TabResponse::from(tab),
                "location_history": {
                    "id": history.id,
                    "table_id": history.table_id,
                    "area_id": history.area_id,
                    "moved_at": history.moved_at
                }
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Fees Operations
// ============================================================================

/// Update tab fees
/// PATCH /tabs/:id/fees
pub async fn update_fees(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTabFeesRequest>,
) -> impl IntoResponse {
    // Cashier+ can update fees
    if let Err(e) = auth.require_cashier() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::update_fees(&state.pool, id, tenant_id, req).await {
        Ok(tab) => (
            StatusCode::OK,
            Json(json!({
                "message": "Tab fees updated",
                "tab": TabResponse::from(tab)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Split/Merge Operations
// ============================================================================

/// Split tab (create new in same session)
/// POST /tabs/:id/split
pub async fn split(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SplitTabRequest>,
) -> impl IntoResponse {
    // Staff can split tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::split(&state.pool, id, tenant_id, req).await {
        Ok((original, new)) => (
            StatusCode::CREATED,
            Json(json!({
                "message": "Tab split successfully",
                "original_tab": TabResponse::from(original),
                "new_tab": TabResponse::from(new)
            })),
        )
            .into_response(),
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// Merge tabs into target
/// POST /tabs/:id/merge
pub async fn merge(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<MergeTabsRequest>,
) -> impl IntoResponse {
    // Staff can merge tabs
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::merge(&state.pool, id, tenant_id, auth.user_id, req).await {
        Ok((target, merged, history)) => {
            let merged_tabs: Vec<_> = merged.into_iter().map(TabResponse::from).collect();
            let merge_history: Vec<_> = history
                .into_iter()
                .map(|h| {
                    json!({
                        "source_tab_id": h.source_tab_id,
                        "merged_at": h.merged_at
                    })
                })
                .collect();

            (
                StatusCode::OK,
                Json(json!({
                    "message": "Tabs merged successfully",
                    "target_tab": TabResponse::from(target),
                    "merged_tabs": merged_tabs,
                    "merge_history": merge_history
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

// ============================================================================
// Transfer Operations
// ============================================================================

/// Transfer items from one tab to another
/// POST /tabs/:id/transfer-items
pub async fn transfer_items(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<TransferItemsRequest>,
) -> impl IntoResponse {
    // Staff can transfer items
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::transfer_items(&state.pool, id, tenant_id, auth.user_id, req).await {
        Ok((source, target, transfers)) => {
            let transfer_records: Vec<TransferRecordResponse> = transfers
                .into_iter()
                .map(TransferRecordResponse::from)
                .collect();

            (
                StatusCode::OK,
                Json(json!({
                    "message": "Items transferred successfully",
                    "source_tab": TabResponse::from(source),
                    "target_tab": TabResponse::from(target),
                    "transfers": transfer_records
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}

/// Split an item between multiple tabs
/// POST /tabs/:id/split-item
pub async fn split_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SplitItemRequest>,
) -> impl IntoResponse {
    // Staff can split items
    if let Err(e) = auth.require_staff() {
        return e.into_response();
    }

    let tenant_id = match auth.require_tenant_id() {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    match TabService::split_item(&state.pool, id, tenant_id, auth.user_id, req).await {
        Ok((source, splits)) => {
            let split_results: Vec<_> = splits
                .into_iter()
                .map(|(tab_id, value)| {
                    json!({
                        "tab_id": tab_id,
                        "value": value
                    })
                })
                .collect();

            (
                StatusCode::OK,
                Json(json!({
                    "message": "Item split successfully",
                    "source_tab": TabResponse::from(source),
                    "splits": split_results
                })),
            )
                .into_response()
        }
        Err(e) => tab_error_to_response(e).into_response(),
    }
}
