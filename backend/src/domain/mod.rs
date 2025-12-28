//! Domain Module
//!
//! Contém a lógica de domínio do sistema, incluindo eventos e handlers.
//!
//! Estrutura inspirada em DDD (Domain Driven Design):
//! - events: Definição dos eventos de domínio (similar a Django signals)
//! - handlers: Reações aos eventos de domínio

pub mod events;
pub mod handlers;
