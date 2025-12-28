//! Domain Event Handlers Module
//!
//! Handlers que reagem aos eventos de domínio.
//! Similar ao receiver de signals no Django.
//!
//! Cada handler é responsável por executar side-effects
//! quando um evento de domínio ocorre.

pub mod table_handlers;

pub use table_handlers::handle_table_event;
