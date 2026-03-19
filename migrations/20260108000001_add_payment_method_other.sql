-- Migration: 20260108000001_add_payment_method_other.sql
-- Description: Add 'other' payment method and 'cancelled' status to payments table
-- Date: 2026-01-08

-- ============================================================
-- UPDATE CHECK CONSTRAINTS FOR PAYMENTS TABLE
-- ============================================================

-- Drop existing constraints
ALTER TABLE payments DROP CONSTRAINT IF EXISTS payments_method_check;
ALTER TABLE payments DROP CONSTRAINT IF EXISTS payments_status_check;

-- Add updated method constraint (includes 'other')
ALTER TABLE payments ADD CONSTRAINT payments_method_check
    CHECK (method IN ('cash', 'pix', 'credit', 'debit', 'voucher', 'courtesy', 'other'));

-- Add updated status constraint (includes 'cancelled')
ALTER TABLE payments ADD CONSTRAINT payments_status_check
    CHECK (status IN ('pending', 'approved', 'rejected', 'refunded', 'cancelled'));

-- ============================================================
-- COMMENTS
-- ============================================================

COMMENT ON CONSTRAINT payments_method_check ON payments IS
    'Valid payment methods: cash, pix, credit, debit, voucher, courtesy, other';

COMMENT ON CONSTRAINT payments_status_check ON payments IS
    'Valid payment statuses: pending, approved, rejected, refunded, cancelled';
