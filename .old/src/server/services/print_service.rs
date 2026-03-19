//! Print Service
//!
//! Service for generating printable receipts and documents.
//! Supports thermal paper 80mm format (standard for restaurants).

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ============================================================================
// Receipt Types
// ============================================================================

/// Receipt line item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptLineItem {
    pub quantity: i32,
    pub name: String,
    pub unit_price: Decimal,
    pub total: Decimal,
    pub notes: Option<String>,
}

/// Receipt totals
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptTotals {
    pub subtotal: Decimal,
    pub service_fee: Option<Decimal>,
    pub service_fee_pct: Option<Decimal>,
    pub discount: Option<Decimal>,
    pub total: Decimal,
}

/// Receipt header info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptHeader {
    pub tenant_name: String,
    pub unit_name: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub cnpj: Option<String>,
}

/// Receipt customer info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptCustomer {
    pub name: Option<String>,
    pub table_number: Option<String>,
    pub tab_number: String,
}

/// Payment info for receipt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptPayment {
    pub method: String,
    pub amount: Decimal,
    pub received: Option<Decimal>,
    pub change: Option<Decimal>,
}

/// Complete receipt data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub header: ReceiptHeader,
    pub customer: ReceiptCustomer,
    pub items: Vec<ReceiptLineItem>,
    pub totals: ReceiptTotals,
    pub payment: Option<ReceiptPayment>,
    pub order_number: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub footer_message: Option<String>,
}

// ============================================================================
// Receipt Formatting
// ============================================================================

impl Receipt {
    /// Generate HTML for thermal printer (80mm width)
    pub fn to_thermal_html(&self) -> String {
        let mut html = String::new();

        // Start document
        html.push_str(
            r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <style>
        @page {
            size: 80mm auto;
            margin: 0;
        }
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        body {
            font-family: 'Courier New', monospace;
            font-size: 12px;
            width: 80mm;
            padding: 5mm;
            line-height: 1.4;
        }
        .header {
            text-align: center;
            border-bottom: 1px dashed #000;
            padding-bottom: 8px;
            margin-bottom: 8px;
        }
        .header h1 {
            font-size: 16px;
            font-weight: bold;
        }
        .header p {
            font-size: 10px;
        }
        .customer {
            margin-bottom: 8px;
            padding-bottom: 8px;
            border-bottom: 1px dashed #000;
        }
        .items {
            margin-bottom: 8px;
        }
        .item {
            display: flex;
            justify-content: space-between;
            margin-bottom: 4px;
        }
        .item-name {
            flex: 1;
        }
        .item-qty {
            width: 30px;
            text-align: center;
        }
        .item-price {
            width: 60px;
            text-align: right;
        }
        .item-notes {
            font-size: 10px;
            font-style: italic;
            margin-left: 30px;
            color: #666;
        }
        .totals {
            border-top: 1px dashed #000;
            padding-top: 8px;
            margin-top: 8px;
        }
        .total-line {
            display: flex;
            justify-content: space-between;
        }
        .total-final {
            font-weight: bold;
            font-size: 14px;
            border-top: 1px solid #000;
            padding-top: 4px;
            margin-top: 4px;
        }
        .payment {
            border-top: 1px dashed #000;
            padding-top: 8px;
            margin-top: 8px;
        }
        .footer {
            text-align: center;
            margin-top: 16px;
            font-size: 10px;
            border-top: 1px dashed #000;
            padding-top: 8px;
        }
        @media print {
            body {
                width: 80mm;
            }
        }
    </style>
</head>
<body>
"#,
        );

        // Header
        html.push_str("<div class=\"header\">\n");
        html.push_str(&format!(
            "<h1>{}</h1>\n",
            escape_html(&self.header.tenant_name)
        ));
        if let Some(ref unit) = self.header.unit_name {
            html.push_str(&format!("<p>{}</p>\n", escape_html(unit)));
        }
        if let Some(ref addr) = self.header.address {
            html.push_str(&format!("<p>{}</p>\n", escape_html(addr)));
        }
        if let Some(ref phone) = self.header.phone {
            html.push_str(&format!("<p>Tel: {}</p>\n", escape_html(phone)));
        }
        if let Some(ref cnpj) = self.header.cnpj {
            html.push_str(&format!("<p>CNPJ: {}</p>\n", escape_html(cnpj)));
        }
        html.push_str("</div>\n");

        // Customer info
        html.push_str("<div class=\"customer\">\n");
        html.push_str(&format!(
            "<p><strong>Comanda:</strong> {}</p>\n",
            escape_html(&self.customer.tab_number)
        ));
        if let Some(ref table) = self.customer.table_number {
            html.push_str(&format!(
                "<p><strong>Mesa:</strong> {}</p>\n",
                escape_html(table)
            ));
        }
        if let Some(ref name) = self.customer.name {
            html.push_str(&format!(
                "<p><strong>Cliente:</strong> {}</p>\n",
                escape_html(name)
            ));
        }
        if let Some(order_num) = self.order_number {
            html.push_str(&format!("<p><strong>Pedido:</strong> #{}</p>\n", order_num));
        }
        html.push_str(&format!(
            "<p><strong>Data:</strong> {}</p>\n",
            self.created_at.format("%d/%m/%Y %H:%M")
        ));
        html.push_str("</div>\n");

        // Items
        html.push_str("<div class=\"items\">\n");
        html.push_str(
            "<div class=\"item\" style=\"font-weight: bold; border-bottom: 1px solid #000;\">\n",
        );
        html.push_str("<span class=\"item-qty\">Qtd</span>\n");
        html.push_str("<span class=\"item-name\">Item</span>\n");
        html.push_str("<span class=\"item-price\">Valor</span>\n");
        html.push_str("</div>\n");

        for item in &self.items {
            html.push_str("<div class=\"item\">\n");
            html.push_str(&format!(
                "<span class=\"item-qty\">{}</span>\n",
                item.quantity
            ));
            html.push_str(&format!(
                "<span class=\"item-name\">{}</span>\n",
                escape_html(&item.name)
            ));
            html.push_str(&format!(
                "<span class=\"item-price\">R$ {:.2}</span>\n",
                item.total
            ));
            html.push_str("</div>\n");
            if let Some(ref notes) = item.notes {
                html.push_str(&format!(
                    "<div class=\"item-notes\">{}</div>\n",
                    escape_html(notes)
                ));
            }
        }
        html.push_str("</div>\n");

        // Totals
        html.push_str("<div class=\"totals\">\n");
        html.push_str(&format!(
            "<div class=\"total-line\"><span>Subtotal:</span><span>R$ {:.2}</span></div>\n",
            self.totals.subtotal
        ));

        if let (Some(fee), Some(pct)) = (self.totals.service_fee, self.totals.service_fee_pct) {
            if fee > Decimal::ZERO {
                html.push_str(&format!("<div class=\"total-line\"><span>Taxa de Serviço ({:.0}%):</span><span>R$ {:.2}</span></div>\n", 
                    pct, fee));
            }
        }

        if let Some(discount) = self.totals.discount {
            if discount > Decimal::ZERO {
                html.push_str(&format!("<div class=\"total-line\"><span>Desconto:</span><span>- R$ {:.2}</span></div>\n", 
                    discount));
            }
        }

        html.push_str(&format!("<div class=\"total-line total-final\"><span>TOTAL:</span><span>R$ {:.2}</span></div>\n", 
            self.totals.total));
        html.push_str("</div>\n");

        // Payment info
        if let Some(ref payment) = self.payment {
            html.push_str("<div class=\"payment\">\n");
            html.push_str(&format!(
                "<div class=\"total-line\"><span>Forma de Pagamento:</span><span>{}</span></div>\n",
                format_payment_method(&payment.method)
            ));
            html.push_str(&format!(
                "<div class=\"total-line\"><span>Valor Pago:</span><span>R$ {:.2}</span></div>\n",
                payment.amount
            ));
            if let Some(received) = payment.received {
                html.push_str(&format!("<div class=\"total-line\"><span>Valor Recebido:</span><span>R$ {:.2}</span></div>\n", 
                    received));
            }
            if let Some(change) = payment.change {
                if change > Decimal::ZERO {
                    html.push_str(&format!("<div class=\"total-line\"><span>Troco:</span><span>R$ {:.2}</span></div>\n", 
                        change));
                }
            }
            html.push_str("</div>\n");
        }

        // Footer
        html.push_str("<div class=\"footer\">\n");
        if let Some(ref msg) = self.footer_message {
            html.push_str(&format!("<p>{}</p>\n", escape_html(msg)));
        } else {
            html.push_str("<p>Obrigado pela preferência!</p>\n");
            html.push_str("<p>Volte sempre!</p>\n");
        }
        html.push_str("</div>\n");

        // End document
        html.push_str("</body>\n</html>");

        html
    }

    /// Generate simplified receipt (no payment details)
    pub fn to_simple_html(&self) -> String {
        let mut receipt = self.clone();
        receipt.payment = None;
        receipt.to_thermal_html()
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Escape HTML special characters
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Format payment method for display
fn format_payment_method(method: &str) -> &'static str {
    match method.to_lowercase().as_str() {
        "cash" => "Dinheiro",
        "pix" => "PIX",
        "credit" => "Cartão de Crédito",
        "debit" => "Cartão de Débito",
        "voucher" => "Voucher",
        "courtesy" => "Cortesia",
        "other" => "Outro",
        _ => "Não informado",
    }
}

// ============================================================================
// Builder
// ============================================================================

/// Receipt builder for easy construction
#[derive(Debug, Default)]
pub struct ReceiptBuilder {
    header: Option<ReceiptHeader>,
    customer: Option<ReceiptCustomer>,
    items: Vec<ReceiptLineItem>,
    totals: Option<ReceiptTotals>,
    payment: Option<ReceiptPayment>,
    order_number: Option<i32>,
    created_at: Option<DateTime<Utc>>,
    footer_message: Option<String>,
}

impl ReceiptBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, header: ReceiptHeader) -> Self {
        self.header = Some(header);
        self
    }

    pub fn customer(mut self, customer: ReceiptCustomer) -> Self {
        self.customer = Some(customer);
        self
    }

    pub fn add_item(mut self, item: ReceiptLineItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: Vec<ReceiptLineItem>) -> Self {
        self.items = items;
        self
    }

    pub fn totals(mut self, totals: ReceiptTotals) -> Self {
        self.totals = Some(totals);
        self
    }

    pub fn payment(mut self, payment: ReceiptPayment) -> Self {
        self.payment = Some(payment);
        self
    }

    pub fn order_number(mut self, num: i32) -> Self {
        self.order_number = Some(num);
        self
    }

    pub fn created_at(mut self, dt: DateTime<Utc>) -> Self {
        self.created_at = Some(dt);
        self
    }

    pub fn footer_message(mut self, msg: String) -> Self {
        self.footer_message = Some(msg);
        self
    }

    pub fn build(self) -> Option<Receipt> {
        Some(Receipt {
            header: self.header?,
            customer: self.customer?,
            items: self.items,
            totals: self.totals?,
            payment: self.payment,
            order_number: self.order_number,
            created_at: self.created_at.unwrap_or_else(Utc::now),
            footer_message: self.footer_message,
        })
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_receipt_builder() {
        let receipt = ReceiptBuilder::new()
            .header(ReceiptHeader {
                tenant_name: "Restaurante Teste".to_string(),
                unit_name: Some("Matriz".to_string()),
                address: Some("Rua Teste, 123".to_string()),
                phone: Some("(11) 1234-5678".to_string()),
                cnpj: None,
            })
            .customer(ReceiptCustomer {
                name: Some("João".to_string()),
                table_number: Some("05".to_string()),
                tab_number: "05-A".to_string(),
            })
            .add_item(ReceiptLineItem {
                quantity: 2,
                name: "Hamburguer".to_string(),
                unit_price: Decimal::new(2500, 2),
                total: Decimal::new(5000, 2),
                notes: Some("Sem cebola".to_string()),
            })
            .totals(ReceiptTotals {
                subtotal: Decimal::new(5000, 2),
                service_fee: Some(Decimal::new(500, 2)),
                service_fee_pct: Some(Decimal::new(10, 0)),
                discount: None,
                total: Decimal::new(5500, 2),
            })
            .build();

        assert!(receipt.is_some());
        let receipt = receipt.unwrap();
        assert_eq!(receipt.header.tenant_name, "Restaurante Teste");
        assert_eq!(receipt.items.len(), 1);
    }

    #[test]
    fn test_escape_html() {
        assert_eq!(escape_html("<script>"), "&lt;script&gt;");
        assert_eq!(escape_html("R$ 10 & 20"), "R$ 10 &amp; 20");
    }

    #[test]
    fn test_format_payment_method() {
        assert_eq!(format_payment_method("cash"), "Dinheiro");
        assert_eq!(format_payment_method("pix"), "PIX");
        assert_eq!(format_payment_method("credit"), "Cartão de Crédito");
    }
}
