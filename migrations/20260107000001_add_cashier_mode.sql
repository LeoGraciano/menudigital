-- Add cashier mode configuration and payment tracking fields
-- Migration: 20260107000001_add_cashier_mode.sql
--
-- This migration adds:
-- 1. cashier_mode to units table (full vs confirmation mode)
-- 2. Payment tracking fields to tabs table
-- 3. External confirmation flag to payments table

-- ============================================================
-- UNITS: Add cashier mode configuration
-- ============================================================

ALTER TABLE units ADD COLUMN cashier_mode VARCHAR(20)
    NOT NULL DEFAULT 'confirmation'
    CHECK (cashier_mode IN ('full', 'confirmation'));

-- COMMENT:
-- 'full' = System processes payments (PDV principal)
-- 'confirmation' = External payment, just confirm (most common case)

-- ============================================================
-- TABS: Add payment tracking fields
-- ============================================================

-- When the tab was actually paid (different from closed_at)
ALTER TABLE tabs ADD COLUMN paid_at TIMESTAMPTZ;

-- Flag to indicate payment was confirmed externally (not processed by our system)
ALTER TABLE tabs ADD COLUMN payment_confirmed_externally BOOLEAN NOT NULL DEFAULT FALSE;

-- Optional hint about payment method used (for statistics in confirmation mode)
ALTER TABLE tabs ADD COLUMN payment_method_hint VARCHAR(20)
    CHECK (payment_method_hint IS NULL OR payment_method_hint IN ('pix', 'credit', 'debit', 'cash', 'voucher', 'other'));

-- ============================================================
-- PAYMENTS: Add external confirmation support
-- ============================================================

-- Flag to identify payments from confirmation mode
ALTER TABLE payments ADD COLUMN is_external_confirmation BOOLEAN NOT NULL DEFAULT FALSE;

-- Add notes field for operator comments
ALTER TABLE payments ADD COLUMN notes TEXT;

-- Add change amount for cash payments
ALTER TABLE payments ADD COLUMN change_amount DECIMAL(10, 2) NOT NULL DEFAULT 0;

-- ============================================================
-- INDEXES
-- ============================================================

-- Index for quickly finding recently paid tabs (for reopen feature)
CREATE INDEX idx_tabs_paid_at ON tabs(paid_at) WHERE paid_at IS NOT NULL;

-- Index for filtering by cashier mode
CREATE INDEX idx_units_cashier_mode ON units(cashier_mode);
