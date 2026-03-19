//! Integration Tests
//!
//! Tests that require a running database and test the full stack.
//! Following Dioxus 0.7 testing patterns with feature flags.
//!
//! Estes testes validam CASOS DE USO REAIS do sistema, não apenas detalhes técnicos.
//! Cada teste representa um fluxo de negócio completo descrito na documentação.

#[cfg(feature = "server")]
pub mod auth_tests;
#[cfg(feature = "server")]
pub mod bar_pub_flow_tests;
#[cfg(feature = "server")]
pub mod database_tests;
#[cfg(feature = "server")]
pub mod endpoints_tests;
#[cfg(feature = "server")]
pub mod health_tests;
#[cfg(feature = "server")]
pub mod kds_flow_tests;
#[cfg(feature = "server")]
pub mod order_service_tests;
#[cfg(feature = "server")]
pub mod repository_tests;
#[cfg(feature = "server")]
pub mod restaurant_flow_tests;
#[cfg(feature = "server")]
pub mod tab_order_integration_tests;
