//! Toast notification component
//!
//! A simple toast notification system for displaying feedback messages.

use dioxus::prelude::*;

/// Toast notification types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastType {
    fn icon(&self) -> &'static str {
        match self {
            ToastType::Success => "✓",
            ToastType::Error => "✕",
            ToastType::Warning => "⚠",
            ToastType::Info => "ℹ",
        }
    }

    fn bg_class(&self) -> &'static str {
        match self {
            ToastType::Success => "bg-green-600",
            ToastType::Error => "bg-red-600",
            ToastType::Warning => "bg-amber-500",
            ToastType::Info => "bg-blue-600",
        }
    }
}

/// A single toast message
#[derive(Debug, Clone, PartialEq)]
pub struct ToastMessage {
    pub id: u32,
    pub message: String,
    pub toast_type: ToastType,
}

/// Toast store for managing notifications
#[derive(Debug, Clone, Copy)]
pub struct ToastStore {
    toasts: Signal<Vec<ToastMessage>>,
    next_id: Signal<u32>,
}

impl ToastStore {
    /// Create a new toast store
    pub fn new() -> Self {
        Self {
            toasts: Signal::new(vec![]),
            next_id: Signal::new(0),
        }
    }

    /// Show a toast notification
    pub fn show(&mut self, message: impl Into<String>, toast_type: ToastType) {
        let id = *self.next_id.read();
        self.next_id.set(id + 1);

        let toast = ToastMessage {
            id,
            message: message.into(),
            toast_type,
        };

        self.toasts.write().push(toast);

        // Auto-dismiss after 4 seconds (browser only)
        #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
        let mut toasts = self.toasts;
        spawn(async move {
            #[cfg(target_arch = "wasm32")]
            {
                use gloo_timers::future::sleep;
                sleep(std::time::Duration::from_secs(4)).await;
                toasts.write().retain(|t| t.id != id);
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = toasts;
        });
    }

    /// Show a success toast
    pub fn success(&mut self, message: impl Into<String>) {
        self.show(message, ToastType::Success);
    }

    /// Show an error toast
    pub fn error(&mut self, message: impl Into<String>) {
        self.show(message, ToastType::Error);
    }

    /// Show a warning toast
    pub fn warning(&mut self, message: impl Into<String>) {
        self.show(message, ToastType::Warning);
    }

    /// Show an info toast
    pub fn info(&mut self, message: impl Into<String>) {
        self.show(message, ToastType::Info);
    }

    /// Dismiss a specific toast
    pub fn dismiss(&mut self, id: u32) {
        self.toasts.write().retain(|t| t.id != id);
    }

    /// Get all current toasts
    pub fn toasts(&self) -> Vec<ToastMessage> {
        self.toasts.read().clone()
    }
}

impl Default for ToastStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Hook to access the toast store
pub fn use_toast() -> ToastStore {
    use_context::<ToastStore>()
}

/// Toast container component - renders all active toasts
/// Place this once at the root of your app (in MainLayout)
#[component]
pub fn ToastContainer() -> Element {
    let toast_store = use_toast();
    let toasts = toast_store.toasts();

    if toasts.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed bottom-4 right-4 z-50 flex flex-col gap-2",
            for toast in toasts {
                Toast {
                    key: "{toast.id}",
                    toast: toast.clone(),
                }
            }
        }
    }
}

/// Individual toast component
#[component]
fn Toast(toast: ToastMessage) -> Element {
    let mut toast_store = use_toast();
    let id = toast.id;

    rsx! {
        div {
            class: "flex items-center gap-3 px-4 py-3 rounded-lg shadow-lg text-white min-w-[280px] max-w-md animate-slide-in {toast.toast_type.bg_class()}",

            // Icon
            span {
                class: "text-lg font-bold",
                "{toast.toast_type.icon()}"
            }

            // Message
            span {
                class: "flex-1 text-sm",
                "{toast.message}"
            }

            // Dismiss button
            button {
                class: "text-white/70 hover:text-white transition-colors",
                onclick: move |_| toast_store.dismiss(id),
                "×"
            }
        }
    }
}
