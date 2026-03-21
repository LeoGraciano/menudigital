//! Bluetooth Printing — ESC/POS Protocol (T5.4)
//!
#![allow(dead_code)]
//! Encodes print jobs as ESC/POS byte sequences for thermal printers.
//!
//! The `Printer` trait abstracts over:
//! - `ConsolePrinter` — prints to stdout (development / tests)
//! - `BluetoothPrinter` — stub that queues ESC/POS bytes for the native layer
//!
//! # Example
//! ```rust
//! use mobile::printing::{customer_receipt, ConsolePrinter, Printer};
//! use rust_decimal_macros::dec;
//!
//! let job = customer_receipt(42, Some("Mesa 5"), &[(2, "Frango", dec!(32.50))], dec!(65.00));
//! ConsolePrinter.print(&job).unwrap();
//! ```

use rust_decimal::Decimal;

// ============================================================================
// Print job and lines
// ============================================================================

/// A formatted receipt, composed of typed lines.
#[derive(Debug, Clone, Default)]
pub struct PrintJob {
    pub lines: Vec<PrintLine>,
}

impl PrintJob {
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a line and returns `&mut Self` for chaining.
    pub fn push(&mut self, line: PrintLine) -> &mut Self {
        self.lines.push(line);
        self
    }

    pub fn title(&mut self, text: impl Into<String>) -> &mut Self {
        self.push(PrintLine::Title(text.into()))
    }

    pub fn text(&mut self, text: impl Into<String>) -> &mut Self {
        self.push(PrintLine::Text(text.into()))
    }

    pub fn item(&mut self, qty: i32, name: impl Into<String>, price: Decimal) -> &mut Self {
        self.push(PrintLine::Item { qty, name: name.into(), price })
    }

    pub fn total(&mut self, label: impl Into<String>, amount: Decimal) -> &mut Self {
        self.push(PrintLine::Total { label: label.into(), amount })
    }

    pub fn separator(&mut self) -> &mut Self {
        self.push(PrintLine::Separator)
    }

    pub fn cut(&mut self) -> &mut Self {
        self.push(PrintLine::Cut)
    }
}

/// A single formatted element within a `PrintJob`.
#[derive(Debug, Clone)]
pub enum PrintLine {
    Title(String),
    Text(String),
    Item { qty: i32, name: String, price: Decimal },
    Total { label: String, amount: Decimal },
    Separator,
    Cut,
}

// ============================================================================
// ESC/POS encoder
// ============================================================================

const ESC: u8 = 0x1b;
const GS: u8 = 0x1d;
const LF: u8 = 0x0a;

// ESC/POS control sequences
const INIT: &[u8] = &[ESC, b'@'];
const DOUBLE_SIZE: &[u8] = &[ESC, b'!', 0x30];
const NORMAL_SIZE: &[u8] = &[ESC, b'!', 0x00];
const CENTER: &[u8] = &[ESC, b'a', 0x01];
const LEFT: &[u8] = &[ESC, b'a', 0x00];
const BOLD_ON: &[u8] = &[ESC, b'E', 0x01];
const BOLD_OFF: &[u8] = &[ESC, b'E', 0x00];
const FULL_CUT: &[u8] = &[GS, b'V', 0x41, 0x00];

/// Encodes a `PrintJob` to ESC/POS bytes suitable for thermal printers.
pub fn encode_escpos(job: &PrintJob) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(INIT);

    for line in &job.lines {
        match line {
            PrintLine::Title(text) => {
                buf.extend_from_slice(DOUBLE_SIZE);
                buf.extend_from_slice(CENTER);
                buf.extend_from_slice(text.as_bytes());
                buf.push(LF);
                buf.extend_from_slice(NORMAL_SIZE);
                buf.extend_from_slice(LEFT);
            }
            PrintLine::Text(text) => {
                buf.extend_from_slice(text.as_bytes());
                buf.push(LF);
            }
            PrintLine::Item { qty, name, price } => {
                // Format: " 2x Frango Grelhado         R$ 32.50"
                let s = format!("{:>2}x {:<24} R${:>7.2}", qty, name, price);
                buf.extend_from_slice(s.as_bytes());
                buf.push(LF);
            }
            PrintLine::Total { label, amount } => {
                buf.extend_from_slice(BOLD_ON);
                let s = format!("{:<28} R${:>7.2}", label, amount);
                buf.extend_from_slice(s.as_bytes());
                buf.push(LF);
                buf.extend_from_slice(BOLD_OFF);
            }
            PrintLine::Separator => {
                buf.extend_from_slice(b"----------------------------------------\n");
            }
            PrintLine::Cut => {
                buf.extend_from_slice(FULL_CUT);
            }
        }
    }

    buf
}

// ============================================================================
// Printer trait
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum PrintError {
    NotConnected,
    SendFailed(String),
}

impl std::fmt::Display for PrintError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PrintError::NotConnected => write!(f, "Impressora não conectada"),
            PrintError::SendFailed(e) => write!(f, "Falha ao imprimir: {}", e),
        }
    }
}

/// Abstracts over different printer backends.
pub trait Printer: Send + Sync {
    fn print(&self, job: &PrintJob) -> Result<(), PrintError>;
}

// ============================================================================
// ConsolePrinter — stdout backend for tests and development
// ============================================================================

/// Renders the print job to stdout. Useful for development and unit tests.
pub struct ConsolePrinter;

impl Printer for ConsolePrinter {
    fn print(&self, job: &PrintJob) -> Result<(), PrintError> {
        for line in &job.lines {
            match line {
                PrintLine::Title(t) => println!("=== {} ===", t),
                PrintLine::Text(t) => println!("{}", t),
                PrintLine::Item { qty, name, price } => {
                    println!("{:>2}x {:<24} R${:>7.2}", qty, name, price)
                }
                PrintLine::Total { label, amount } => {
                    println!("** {:<26} R${:>7.2}", label, amount)
                }
                PrintLine::Separator => println!("{}", "-".repeat(40)),
                PrintLine::Cut => println!("[--- CORTE ---]"),
            }
        }
        Ok(())
    }
}

// ============================================================================
// BluetoothPrinter — native Bluetooth stub
// ============================================================================

/// Bluetooth thermal printer stub.
///
/// In production, replace the `print` body with a call to the platform
/// Bluetooth API (Android `BluetoothSocket` or iOS `ExternalAccessory`)
/// using FFI or a native plugin.
pub struct BluetoothPrinter {
    /// Bluetooth device MAC address (Android) or UUID (iOS).
    pub device_address: String,
}

impl Printer for BluetoothPrinter {
    fn print(&self, job: &PrintJob) -> Result<(), PrintError> {
        let bytes = encode_escpos(job);
        tracing::info!(
            device = %self.device_address,
            bytes = bytes.len(),
            "Bluetooth print job queued (native send not yet implemented)"
        );
        // TODO: send `bytes` via native Bluetooth layer
        Err(PrintError::NotConnected)
    }
}

// ============================================================================
// Receipt builders
// ============================================================================

/// Kitchen ticket — item names and quantities only (no prices).
pub fn kitchen_receipt(
    order_number: i32,
    table_name: Option<&str>,
    items: &[(i32, &str)],
) -> PrintJob {
    let mut job = PrintJob::new();
    job.title("COZINHA");
    job.separator();
    job.text(format!("Pedido #{}", order_number));
    if let Some(t) = table_name {
        job.text(format!("Mesa: {}", t));
    }
    job.separator();
    for (qty, name) in items {
        job.text(format!("{:>2}x  {}", qty, name));
    }
    job.separator();
    job.cut();
    job
}

/// Customer receipt — full itemized bill with total.
pub fn customer_receipt(
    order_number: i32,
    table_name: Option<&str>,
    items: &[(i32, &str, Decimal)],
    total: Decimal,
) -> PrintJob {
    let mut job = PrintJob::new();
    job.title("Menu Digital");
    job.separator();
    job.text(format!("Pedido #{}", order_number));
    if let Some(t) = table_name {
        job.text(format!("Mesa: {}", t));
    }
    job.separator();
    for (qty, name, price) in items {
        job.item(*qty, *name, *price);
    }
    job.separator();
    job.total("TOTAL", total);
    job.separator();
    job.text("Obrigado pela visita!");
    job.cut();
    job
}
