//! Printing Tests (T5.4)
//!
//! Validates ESC/POS encoding and receipt builder logic.

use rust_decimal_macros::dec;

use mobile::printing::{
    ConsolePrinter, PrintJob, PrintLine, PrintError, Printer,
    customer_receipt, encode_escpos, kitchen_receipt,
};

// ============================================================================
// PrintJob builder tests
// ============================================================================

#[test]
fn test_print_job_starts_empty() {
    let job = PrintJob::new();
    assert!(job.lines.is_empty());
}

#[test]
fn test_print_job_push_title() {
    let mut job = PrintJob::new();
    job.title("COZINHA");
    assert_eq!(job.lines.len(), 1);
    assert!(matches!(&job.lines[0], PrintLine::Title(t) if t == "COZINHA"));
}

#[test]
fn test_print_job_chaining() {
    let mut job = PrintJob::new();
    job.title("Header").separator().text("Line 1").cut();
    assert_eq!(job.lines.len(), 4);
}

#[test]
fn test_print_job_item_line() {
    let mut job = PrintJob::new();
    job.item(3, "Frango Grelhado", dec!(32.50));
    assert!(matches!(&job.lines[0], PrintLine::Item { qty: 3, .. }));
}

#[test]
fn test_print_job_total_line() {
    let mut job = PrintJob::new();
    job.total("TOTAL", dec!(97.50));
    assert!(matches!(&job.lines[0], PrintLine::Total { amount, .. } if *amount == dec!(97.50)));
}

// ============================================================================
// ESC/POS encoder tests
// ============================================================================

#[test]
fn test_encode_empty_job_has_init_bytes() {
    let job = PrintJob::new();
    let bytes = encode_escpos(&job);
    // Init sequence: ESC @ (0x1b 0x40)
    assert!(bytes.len() >= 2);
    assert_eq!(bytes[0], 0x1b);
    assert_eq!(bytes[1], b'@');
}

#[test]
fn test_encode_contains_text_bytes() {
    let mut job = PrintJob::new();
    job.text("Olá");
    let bytes = encode_escpos(&job);
    let text_bytes = "Olá".as_bytes();
    let position = bytes
        .windows(text_bytes.len())
        .position(|w| w == text_bytes);
    assert!(position.is_some(), "Text bytes not found in ESC/POS output");
}

#[test]
fn test_encode_cut_ends_with_cut_sequence() {
    let mut job = PrintJob::new();
    job.cut();
    let bytes = encode_escpos(&job);
    // GS V A 0 = full cut
    let cut_seq = &[0x1d_u8, b'V', 0x41, 0x00];
    assert!(bytes.ends_with(cut_seq));
}

#[test]
fn test_encode_separator_contains_dashes() {
    let mut job = PrintJob::new();
    job.separator();
    let bytes = encode_escpos(&job);
    assert!(bytes.contains(&b'-'));
}

#[test]
fn test_encode_item_contains_price_digits() {
    let mut job = PrintJob::new();
    job.item(2, "Pizza", dec!(45.00));
    let bytes = encode_escpos(&job);
    let s = String::from_utf8_lossy(&bytes);
    assert!(s.contains("45"), "Price should appear in encoded output");
    assert!(s.contains("2x"), "Quantity should appear");
}

// ============================================================================
// Receipt builder tests
// ============================================================================

#[test]
fn test_kitchen_receipt_has_title_and_items() {
    let job = kitchen_receipt(12, Some("Mesa 3"), &[(2, "Frango"), (1, "Arroz")]);
    let has_title = job.lines.iter().any(|l| matches!(l, PrintLine::Title(_)));
    let has_cut = job.lines.iter().any(|l| matches!(l, PrintLine::Cut));
    assert!(has_title);
    assert!(has_cut);
    assert!(job.lines.len() > 3);
}

#[test]
fn test_kitchen_receipt_no_table() {
    let job = kitchen_receipt(5, None, &[(1, "Suco")]);
    let bytes = encode_escpos(&job);
    let s = String::from_utf8_lossy(&bytes);
    assert!(!s.contains("Mesa:"));
}

#[test]
fn test_customer_receipt_has_total() {
    let job = customer_receipt(
        7,
        Some("Mesa 1"),
        &[(3, "Frango", dec!(32.50))],
        dec!(97.50),
    );
    let has_total = job.lines.iter().any(|l| matches!(l, PrintLine::Total { .. }));
    assert!(has_total);
}

#[test]
fn test_customer_receipt_total_amount() {
    let job = customer_receipt(1, None, &[(1, "Item", dec!(10.00))], dec!(10.00));
    for line in &job.lines {
        if let PrintLine::Total { amount, .. } = line {
            assert_eq!(*amount, dec!(10.00));
            return;
        }
    }
    panic!("No Total line found in customer receipt");
}

// ============================================================================
// ConsolePrinter tests
// ============================================================================

#[test]
fn test_console_printer_succeeds() {
    let mut job = PrintJob::new();
    job.title("Test").text("Line 1").separator().cut();
    let result = ConsolePrinter.print(&job);
    assert!(result.is_ok());
}

#[test]
fn test_console_printer_empty_job() {
    let job = PrintJob::new();
    assert!(ConsolePrinter.print(&job).is_ok());
}

// ============================================================================
// PrintError tests
// ============================================================================

#[test]
fn test_print_error_not_connected_display() {
    let err = PrintError::NotConnected;
    let s = err.to_string();
    assert!(!s.is_empty());
    assert!(s.contains("conectada") || s.contains("connected"));
}

#[test]
fn test_print_error_send_failed_display() {
    let err = PrintError::SendFailed("timeout".to_string());
    let s = err.to_string();
    assert!(s.contains("timeout"));
}
