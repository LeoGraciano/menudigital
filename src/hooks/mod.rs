//! Custom Hooks
//!
//! Reusable hooks for the application.

mod use_auth_guard;
mod use_websocket;

pub use use_auth_guard::use_auth_guard;
pub use use_websocket::{
    use_kds_websocket, use_kds_polling,
    UseKdsWebSocket, UseKdsPolling,
    WsStatus, WsState, KdsServerEvent, KdsClientEvent, KdsOrderEvent,
};
