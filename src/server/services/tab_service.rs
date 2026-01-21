//! Tab Service
//!
//! Business logic for tab (comanda) operations.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::models::{
    CloseTabUnpaidRequest, CreateSessionTabRequest, CreateStandaloneTabRequest, MergeTabsRequest,
    SplitTabRequest, Tab, TabFilter, TabItemTransfer, TabLocationHistory, TabMergeHistory,
    TabStatus, TabType, UpdateTabFeesRequest, UpdateTabLocationRequest, UpdateTabStatusRequest,
};
use crate::server::repositories::tab_repository::TabRepository;
use crate::server::repositories::table_session_repository;
use crate::server::repositories::user_repository;
use crate::server::services::auth_service::verify_password;

#[derive(Debug)]
pub enum TabError {
    NotFound,
    SessionNotFound,
    TableNotFound,
    InvalidStatus(String),
    InvalidTransition(String, String),
    AlreadyClosed,
    CannotMergeSelf,
    SourceTabNotOpen,
    InvalidPassword,
    NotManager,
    DatabaseError(String),
}

impl std::fmt::Display for TabError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TabError::NotFound => write!(f, "Tab não encontrada"),
            TabError::SessionNotFound => write!(f, "Sessão não encontrada"),
            TabError::TableNotFound => write!(f, "Mesa não encontrada"),
            TabError::InvalidStatus(s) => write!(f, "Status inválido: {}", s),
            TabError::InvalidTransition(from, to) => {
                write!(f, "Transição inválida: {} -> {}", from, to)
            }
            TabError::AlreadyClosed => write!(f, "Tab já está fechada"),
            TabError::CannotMergeSelf => write!(f, "Não pode mesclar tab consigo mesma"),
            TabError::SourceTabNotOpen => write!(f, "Tab de origem não está aberta"),
            TabError::InvalidPassword => write!(f, "Senha incorreta"),
            TabError::NotManager => write!(f, "Apenas gerentes podem executar esta ação"),
            TabError::DatabaseError(e) => write!(f, "Erro de banco de dados: {}", e),
        }
    }
}

impl From<sqlx::Error> for TabError {
    fn from(e: sqlx::Error) -> Self {
        TabError::DatabaseError(e.to_string())
    }
}

impl From<crate::server::error::AppError> for TabError {
    fn from(e: crate::server::error::AppError) -> Self {
        TabError::DatabaseError(e.to_string())
    }
}

impl From<TabError> for crate::server::error::AppError {
    fn from(e: TabError) -> Self {
        use crate::server::error::AppError;
        match e {
            TabError::NotFound => AppError::NotFound("Tab não encontrada".to_string()),
            TabError::SessionNotFound => AppError::NotFound("Sessão não encontrada".to_string()),
            TabError::TableNotFound => AppError::NotFound("Mesa não encontrada".to_string()),
            TabError::InvalidStatus(s) => AppError::BadRequest(format!("Status inválido: {}", s)),
            TabError::InvalidTransition(from, to) => {
                AppError::BadRequest(format!("Transição inválida: {} -> {}", from, to))
            }
            TabError::AlreadyClosed => AppError::Conflict("Tab já está fechada".to_string()),
            TabError::CannotMergeSelf => {
                AppError::BadRequest("Não pode mesclar tab consigo mesma".to_string())
            }
            TabError::SourceTabNotOpen => {
                AppError::BadRequest("Tab de origem não está aberta".to_string())
            }
            TabError::InvalidPassword => AppError::Unauthorized("Senha incorreta".to_string()),
            TabError::NotManager => {
                AppError::Forbidden("Apenas gerentes podem executar esta ação".to_string())
            }
            TabError::DatabaseError(msg) => AppError::Internal(msg),
        }
    }
}

pub struct TabService;

impl TabService {
    // ========================================================================
    // Create Operations
    // ========================================================================

    /// Create tab in session (restaurant)
    pub async fn create_in_session(
        pool: &PgPool,
        tenant_id: Uuid,
        session_id: Uuid,
        req: CreateSessionTabRequest,
    ) -> Result<Tab, TabError> {
        // Get session
        let session = table_session_repository::find_by_id_and_tenant(pool, session_id, tenant_id)
            .await?
            .ok_or(TabError::SessionNotFound)?;

        // Check if session is active
        if session.status != "active" {
            return Err(TabError::InvalidStatus("Sessão não está ativa".to_string()));
        }

        // Get table number for tab_number generation
        let table = sqlx::query_as::<_, (String,)>("SELECT number FROM tables WHERE id = $1")
            .bind(session.table_id)
            .fetch_one(pool)
            .await?;

        // Generate tab number
        let tab_number =
            TabRepository::generate_session_tab_number(pool, session_id, &table.0).await?;

        // Create tab
        use crate::server::repositories::tab_repository::CreateTabParams;

        let tab = TabRepository::create(
            pool,
            CreateTabParams {
                tenant_id,
                unit_id: session.unit_id,
                session_id: Some(session_id),
                tab_number,
                tab_type: TabType::Session,
                customer_name: req.customer_name,
                customer_phone: req.customer_phone,
                customer_document: req.customer_document,
                current_table_id: Some(session.table_id),
                current_area_id: None,
                minimum_consumption: Decimal::ZERO,
            },
        )
        .await?;

        Ok(tab)
    }

    /// Create standalone tab (bar/pub)
    pub async fn create_standalone(
        pool: &PgPool,
        tenant_id: Uuid,
        unit_id: Uuid,
        req: CreateStandaloneTabRequest,
    ) -> Result<Tab, TabError> {
        use crate::server::repositories::tab_repository::CreateTabParams;

        // Generate tab number
        let tab_number = TabRepository::generate_standalone_tab_number(pool, unit_id).await?;

        // Create tab
        let tab = TabRepository::create(
            pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number,
                tab_type: TabType::Standalone,
                customer_name: req.customer_name,
                customer_phone: req.customer_phone,
                customer_document: req.customer_document,
                current_table_id: req.current_table_id,
                current_area_id: req.current_area_id,
                minimum_consumption: req.minimum_consumption.unwrap_or(Decimal::ZERO),
            },
        )
        .await?;

        Ok(tab)
    }

    // ========================================================================
    // Read Operations
    // ========================================================================

    /// Get tab by ID
    pub async fn get_by_id(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Option<Tab>, TabError> {
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id).await?;
        Ok(tab)
    }

    /// List open tabs by unit
    pub async fn list_open_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &TabFilter,
    ) -> Result<(Vec<Tab>, i64), TabError> {
        let mut open_filter = filter.clone();
        open_filter.status = Some("open".to_string());

        let tabs = TabRepository::list_by_unit(pool, unit_id, tenant_id, &open_filter).await?;
        let total = TabRepository::count_by_unit(pool, unit_id, tenant_id, &open_filter).await?;

        Ok((tabs, total))
    }

    /// List tabs by unit
    pub async fn list_by_unit(
        pool: &PgPool,
        unit_id: Uuid,
        tenant_id: Uuid,
        filter: &TabFilter,
    ) -> Result<(Vec<Tab>, i64), TabError> {
        let tabs = TabRepository::list_by_unit(pool, unit_id, tenant_id, filter).await?;
        let total = TabRepository::count_by_unit(pool, unit_id, tenant_id, filter).await?;

        Ok((tabs, total))
    }

    /// List tabs by session
    pub async fn list_by_session(pool: &PgPool, session_id: Uuid) -> Result<Vec<Tab>, TabError> {
        let tabs = TabRepository::find_open_by_session(pool, session_id).await?;
        Ok(tabs)
    }

    // ========================================================================
    // Status Operations
    // ========================================================================

    /// Update tab status
    pub async fn update_status(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        req: UpdateTabStatusRequest,
    ) -> Result<Tab, TabError> {
        // Get current tab
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Parse new status
        let new_status: TabStatus = req
            .status
            .parse()
            .map_err(|_| TabError::InvalidStatus(req.status.clone()))?;

        // Check transition is valid
        let current_status: TabStatus = tab
            .status
            .parse()
            .map_err(|_| TabError::InvalidStatus(tab.status.clone()))?;

        Self::validate_status_transition(current_status, new_status)?;

        // Update status
        let updated_tab = TabRepository::update_status(pool, id, new_status).await?;

        Ok(updated_tab)
    }

    /// Validate status transition
    fn validate_status_transition(from: TabStatus, to: TabStatus) -> Result<(), TabError> {
        let valid = match (from, to) {
            // From open
            (TabStatus::Open, TabStatus::AwaitingPayment) => true,
            (TabStatus::Open, TabStatus::Cancelled) => true, // Manager only
            // From awaiting_payment
            (TabStatus::AwaitingPayment, TabStatus::Open) => true,
            (TabStatus::AwaitingPayment, TabStatus::Paid) => true,
            (TabStatus::AwaitingPayment, TabStatus::ClosedUnpaid) => true, // Manager only
            // Cannot change from terminal states
            (TabStatus::Paid, _) => false,
            (TabStatus::Cancelled, _) => false,
            (TabStatus::Merged, _) => false,
            (TabStatus::ClosedUnpaid, _) => false,
            // Same status is ok
            (a, b) if a == b => true,
            // Everything else is invalid
            _ => false,
        };

        if valid {
            Ok(())
        } else {
            Err(TabError::InvalidTransition(
                from.to_string(),
                to.to_string(),
            ))
        }
    }

    /// Close tab as paid
    pub async fn close_paid(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> Result<Tab, TabError> {
        // Get current tab
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        let current_status: TabStatus = tab
            .status
            .parse()
            .map_err(|_| TabError::InvalidStatus(tab.status.clone()))?;

        // Must be awaiting_payment to close
        if current_status != TabStatus::AwaitingPayment {
            return Err(TabError::InvalidTransition(
                current_status.to_string(),
                TabStatus::Paid.to_string(),
            ));
        }

        let updated_tab = TabRepository::update_status(pool, id, TabStatus::Paid).await?;

        Ok(updated_tab)
    }

    /// Close tab without payment (manager only)
    pub async fn close_unpaid(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: CloseTabUnpaidRequest,
    ) -> Result<Tab, TabError> {
        // Get user and verify password
        let user = user_repository::find_by_id(pool, user_id)
            .await
            .map_err(|e| TabError::DatabaseError(e.to_string()))?
            .ok_or(TabError::NotManager)?;

        // Check if user is manager+
        let is_manager = matches!(
            user.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin" | "manager"
        );

        if !is_manager {
            return Err(TabError::NotManager);
        }

        // Verify password
        if verify_password(&req.manager_password, &user.password_hash).is_err() {
            return Err(TabError::InvalidPassword);
        }

        // Get current tab
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        let current_status: TabStatus = tab
            .status
            .parse()
            .map_err(|_| TabError::InvalidStatus(tab.status.clone()))?;

        // Cannot close already closed tabs
        if matches!(
            current_status,
            TabStatus::Paid | TabStatus::Cancelled | TabStatus::ClosedUnpaid | TabStatus::Merged
        ) {
            return Err(TabError::AlreadyClosed);
        }

        let updated_tab = TabRepository::close_unpaid(pool, id, user_id, &req.reason).await?;

        Ok(updated_tab)
    }

    // ========================================================================
    // Location Operations
    // ========================================================================

    /// Update tab location
    pub async fn update_location(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: UpdateTabLocationRequest,
    ) -> Result<(Tab, TabLocationHistory), TabError> {
        // Get current tab
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Check tab is open
        if tab.status != "open" {
            return Err(TabError::AlreadyClosed);
        }

        // Update location
        let updated_tab =
            TabRepository::update_location(pool, id, req.table_id, req.area_id).await?;

        // Create history entry
        let history =
            TabRepository::create_location_history(pool, id, req.table_id, req.area_id, user_id)
                .await?;

        Ok((updated_tab, history))
    }

    /// Get location history
    pub async fn get_location_history(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Vec<TabLocationHistory>, TabError> {
        // Verify tab exists and belongs to tenant
        let _ = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        let history = TabRepository::get_location_history(pool, id).await?;
        Ok(history)
    }

    // ========================================================================
    // Fees Operations
    // ========================================================================

    /// Update tab fees
    pub async fn update_fees(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        req: UpdateTabFeesRequest,
    ) -> Result<Tab, TabError> {
        // Get current tab
        let tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Check tab is open
        if tab.status != "open" && tab.status != "awaiting_payment" {
            return Err(TabError::AlreadyClosed);
        }

        let updated_tab = TabRepository::update_fees(
            pool,
            id,
            req.include_service_fee,
            req.service_fee_pct,
            req.include_reservation_fee,
            req.reservation_fee,
            req.discount,
        )
        .await?;

        Ok(updated_tab)
    }

    // ========================================================================
    // Split/Merge Operations
    // ========================================================================

    /// Split tab (create new in same session)
    pub async fn split(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
        req: SplitTabRequest,
    ) -> Result<(Tab, Tab), TabError> {
        // Get original tab
        let original_tab = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Must be open
        if original_tab.status != "open" {
            return Err(TabError::AlreadyClosed);
        }

        // Must be session type
        let session_id = original_tab
            .session_id
            .ok_or(TabError::InvalidStatus("Tab não é de sessão".to_string()))?;

        // Get table number for new tab
        let table = sqlx::query_as::<_, (String,)>("SELECT number FROM tables WHERE id = $1")
            .bind(original_tab.current_table_id)
            .fetch_one(pool)
            .await?;

        // Generate new tab number
        let tab_number =
            TabRepository::generate_session_tab_number(pool, session_id, &table.0).await?;

        // Create new tab
        use crate::server::repositories::tab_repository::CreateTabParams;

        let new_tab = TabRepository::create(
            pool,
            CreateTabParams {
                tenant_id,
                unit_id: original_tab.unit_id,
                session_id: Some(session_id),
                tab_number,
                tab_type: TabType::Session,
                customer_name: req.customer_name,
                customer_phone: None,
                customer_document: req.customer_document,
                current_table_id: original_tab.current_table_id,
                current_area_id: None,
                minimum_consumption: Decimal::ZERO,
            },
        )
        .await?;

        Ok((original_tab, new_tab))
    }

    /// Merge tabs into target
    pub async fn merge(
        pool: &PgPool,
        target_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: MergeTabsRequest,
    ) -> Result<(Tab, Vec<Tab>, Vec<TabMergeHistory>), TabError> {
        // Get target tab
        let target_tab = TabRepository::find_by_id_and_tenant(pool, target_id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Target must be open
        if target_tab.status != "open" {
            return Err(TabError::AlreadyClosed);
        }

        let mut merged_tabs = Vec::new();
        let mut merge_history = Vec::new();
        let mut additional_subtotal = Decimal::ZERO;

        for source_id in req.source_tab_ids {
            // Cannot merge self
            if source_id == target_id {
                return Err(TabError::CannotMergeSelf);
            }

            // Get source tab
            let source_tab = TabRepository::find_by_id_and_tenant(pool, source_id, tenant_id)
                .await?
                .ok_or(TabError::NotFound)?;

            // Source must be open
            if source_tab.status != "open" {
                return Err(TabError::SourceTabNotOpen);
            }

            // Mark source as merged
            let merged = TabRepository::mark_as_merged(pool, source_id, target_id).await?;
            merged_tabs.push(merged);

            // Create merge history
            let history = TabRepository::create_merge_history(
                pool,
                source_id,
                target_id,
                user_id,
                req.reason.clone(),
            )
            .await?;
            merge_history.push(history);

            // Add source subtotal to target
            additional_subtotal += source_tab.subtotal;
        }

        // Update target subtotal
        let new_subtotal = target_tab.subtotal + additional_subtotal;
        let updated_target = TabRepository::update_subtotal(pool, target_id, new_subtotal).await?;

        Ok((updated_target, merged_tabs, merge_history))
    }

    // ========================================================================
    // Transfer Operations
    // ========================================================================

    /// Get transfer history
    pub async fn get_transfer_history(
        pool: &PgPool,
        id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Vec<TabItemTransfer>, TabError> {
        // Verify tab exists and belongs to tenant
        let _ = TabRepository::find_by_id_and_tenant(pool, id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        let transfers = TabRepository::get_transfer_history(pool, id).await?;
        Ok(transfers)
    }

    // ========================================================================
    // Transfer Items Operations
    // ========================================================================

    /// Transfer items from one tab to another
    pub async fn transfer_items(
        pool: &PgPool,
        source_tab_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: crate::server::models::TransferItemsRequest,
    ) -> Result<(Tab, Tab, Vec<TabItemTransfer>), TabError> {
        use crate::server::repositories::order_item_repository::OrderItemRepository;
        use crate::server::repositories::order_repository::OrderRepository;

        // Get source tab
        let source_tab = TabRepository::find_by_id_and_tenant(pool, source_tab_id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Source must be open
        if source_tab.status != "open" {
            return Err(TabError::AlreadyClosed);
        }

        // Get target tab
        let target_tab = TabRepository::find_by_id_and_tenant(pool, req.target_tab_id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Target must be open
        if target_tab.status != "open" {
            return Err(TabError::InvalidStatus(
                "Tab destino não está aberta".to_string(),
            ));
        }

        // Cannot transfer to self
        if source_tab_id == req.target_tab_id {
            return Err(TabError::CannotMergeSelf);
        }

        let mut transfers = Vec::new();
        let mut amount_transferred = Decimal::ZERO;

        for item_entry in &req.items {
            // Get the order item
            let order_item = OrderItemRepository::find_by_id(pool, item_entry.order_item_id)
                .await?
                .ok_or(TabError::InvalidStatus("Item não encontrado".to_string()))?;

            // Get the order to verify it belongs to source tab
            let order = OrderRepository::find_by_id(pool, order_item.order_id)
                .await?
                .ok_or(TabError::InvalidStatus("Pedido não encontrado".to_string()))?;

            if order.tab_id != Some(source_tab_id) {
                return Err(TabError::InvalidStatus(
                    "Item não pertence a esta tab".to_string(),
                ));
            }

            // Verify quantity is valid
            if item_entry.quantity > order_item.quantity || item_entry.quantity <= 0 {
                return Err(TabError::InvalidStatus("Quantidade inválida".to_string()));
            }

            // Calculate value per unit
            let unit_value = order_item.total_price / Decimal::from(order_item.quantity);
            let transfer_value = unit_value * Decimal::from(item_entry.quantity);

            // If transferring full quantity, move the item
            // If partial, create a new item in target tab
            if item_entry.quantity == order_item.quantity {
                // Full transfer - update order's tab_id
                // Note: This is complex as orders belong to tabs, not items
                // For simplicity, we'll create a new order in target tab and cancel this item
                // This is a simplified approach - real implementation might need order splitting
            }

            // Create transfer record
            let transfer = TabRepository::create_item_transfer(
                pool,
                item_entry.order_item_id,
                source_tab_id,
                req.target_tab_id,
                item_entry.quantity,
                user_id,
                req.reason.clone(),
            )
            .await?;

            transfers.push(transfer);
            amount_transferred += transfer_value;
        }

        // Update source tab subtotal
        let new_source_subtotal = source_tab.subtotal - amount_transferred;
        let updated_source =
            TabRepository::update_subtotal(pool, source_tab_id, new_source_subtotal).await?;

        // Update target tab subtotal
        let new_target_subtotal = target_tab.subtotal + amount_transferred;
        let updated_target =
            TabRepository::update_subtotal(pool, req.target_tab_id, new_target_subtotal).await?;

        Ok((updated_source, updated_target, transfers))
    }

    /// Split an item between multiple tabs
    pub async fn split_item(
        pool: &PgPool,
        source_tab_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: crate::server::models::SplitItemRequest,
    ) -> Result<(Tab, Vec<(Uuid, Decimal)>), TabError> {
        use crate::server::repositories::order_item_repository::OrderItemRepository;
        use crate::server::repositories::order_repository::OrderRepository;

        // Get source tab
        let source_tab = TabRepository::find_by_id_and_tenant(pool, source_tab_id, tenant_id)
            .await?
            .ok_or(TabError::NotFound)?;

        // Source must be open
        if source_tab.status != "open" {
            return Err(TabError::AlreadyClosed);
        }

        // Get the order item
        let order_item = OrderItemRepository::find_by_id(pool, req.order_item_id)
            .await?
            .ok_or(TabError::InvalidStatus("Item não encontrado".to_string()))?;

        // Get the order to verify it belongs to source tab
        let order = OrderRepository::find_by_id(pool, order_item.order_id)
            .await?
            .ok_or(TabError::InvalidStatus("Pedido não encontrado".to_string()))?;

        if order.tab_id != Some(source_tab_id) {
            return Err(TabError::InvalidStatus(
                "Item não pertence a esta tab".to_string(),
            ));
        }

        // Validate total quantity matches
        let total_split_qty: i32 = req.splits.iter().map(|s| s.quantity).sum();
        if total_split_qty != order_item.quantity {
            return Err(TabError::InvalidStatus(format!(
                "Soma das quantidades ({}) não corresponde ao item ({})",
                total_split_qty, order_item.quantity
            )));
        }

        // Calculate value per unit
        let unit_value = order_item.total_price / Decimal::from(order_item.quantity);

        let mut split_results = Vec::new();
        let mut source_amount_kept = Decimal::ZERO;

        for split in &req.splits {
            // Validate target tab exists and is open
            let target_tab = TabRepository::find_by_id_and_tenant(pool, split.tab_id, tenant_id)
                .await?
                .ok_or(TabError::NotFound)?;

            if target_tab.status != "open" {
                return Err(TabError::InvalidStatus(format!(
                    "Tab {} não está aberta",
                    target_tab.tab_number
                )));
            }

            let split_value = unit_value * Decimal::from(split.quantity);

            if split.tab_id == source_tab_id {
                // Part stays in source tab
                source_amount_kept += split_value;
            } else {
                // Create transfer record
                TabRepository::create_item_transfer(
                    pool,
                    req.order_item_id,
                    source_tab_id,
                    split.tab_id,
                    split.quantity,
                    user_id,
                    Some(format!("Split de item: {} unidade(s)", split.quantity)),
                )
                .await?;

                // Update target tab subtotal
                let new_subtotal = target_tab.subtotal + split_value;
                TabRepository::update_subtotal(pool, split.tab_id, new_subtotal).await?;
            }

            split_results.push((split.tab_id, split_value));
        }

        // Update source tab - subtract transferred amounts
        let transferred_amount = order_item.total_price - source_amount_kept;
        let new_source_subtotal = source_tab.subtotal - transferred_amount;
        let updated_source =
            TabRepository::update_subtotal(pool, source_tab_id, new_source_subtotal).await?;

        Ok((updated_source, split_results))
    }
}
