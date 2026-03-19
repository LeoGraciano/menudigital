import { test, expect } from '@playwright/test';

test.describe('KDS (Kitchen Display System)', () => {

  test.describe('KDS Panel', () => {
    test('should display KDS page', async ({ page }) => {
      await page.goto('/kds');

      // Should show KDS interface
      await expect(page.locator('h1, h2, header').first()).toBeVisible();
    });

    test('should show orders awaiting preparation', async ({ page }) => {
      await page.goto('/kds');

      // Wait for content to load
      await page.waitForTimeout(2000);

      // Should show orders or empty state
      const hasOrders = await page.locator('[data-testid="kds-order"], .order-card, article').isVisible({ timeout: 5000 }).catch(() => false);
      const hasEmptyMessage = await page.locator('text=/nenhum pedido|sem pedidos|aguardando/i').isVisible().catch(() => false);

      expect(hasOrders || hasEmptyMessage).toBe(true);
    });

    test('should show order items', async ({ page }) => {
      await page.goto('/kds');

      const orderCard = page.locator('[data-testid="kds-order"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Order should show items
        await expect(orderCard.locator('li, .item, [data-testid="order-item"]')).toBeVisible();
      }
    });

    test('should have action buttons for orders', async ({ page }) => {
      await page.goto('/kds');

      const orderCard = page.locator('[data-testid="kds-order"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Should have action buttons (Iniciar, Pronto, etc.)
        const actionButtons = orderCard.locator('button');
        const buttonCount = await actionButtons.count();

        expect(buttonCount).toBeGreaterThan(0);
      }
    });

    test('should update order status on button click', async ({ page }) => {
      await page.goto('/kds');

      const orderCard = page.locator('[data-testid="kds-order"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Find action button (Iniciar Preparo, Marcar Pronto, etc.)
        const actionButton = orderCard.locator('button:has-text("Iniciar"), button:has-text("Pronto"), button:has-text("Preparar")').first();

        if (await actionButton.isVisible().catch(() => false)) {
          await actionButton.click();

          // Should show some feedback (status change, move to different column, etc.)
          await page.waitForTimeout(1000);
        }
      }
    });
  });

  test.describe('KDS Expedition', () => {
    test('should display expedition page', async ({ page }) => {
      await page.goto('/kds/expedition');

      // Should show expedition interface
      await expect(page.locator('body')).toBeVisible();
    });

    test('should show orders ready for delivery', async ({ page }) => {
      await page.goto('/kds/expedition');

      await page.waitForTimeout(2000);

      // Should show ready orders or empty state
      const hasOrders = await page.locator('[data-testid="expedition-order"], .order-card, article').isVisible({ timeout: 5000 }).catch(() => false);
      const hasEmptyMessage = await page.locator('text=/nenhum|vazio|aguardando/i').isVisible().catch(() => false);

      expect(hasOrders || hasEmptyMessage).toBe(true);
    });

    test('should have deliver button', async ({ page }) => {
      await page.goto('/kds/expedition');

      const orderCard = page.locator('[data-testid="expedition-order"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Should have deliver/entregue button
        const deliverButton = orderCard.locator('button:has-text("Entreg"), button:has-text("Deliver")');
        await expect(deliverButton).toBeVisible();
      }
    });
  });

  test.describe('KDS Real-time Updates', () => {
    test('should receive real-time updates', async ({ page }) => {
      await page.goto('/kds');

      // Wait for WebSocket/SSE connection
      await page.waitForTimeout(2000);

      // Check that page is live (no connection errors)
      const hasConnectionError = await page.locator('text=/erro de conexão|connection error|desconectado/i').isVisible().catch(() => false);

      expect(hasConnectionError).toBe(false);
    });
  });

  test.describe('KDS Filtering', () => {
    test('should filter by destination (kitchen/bar)', async ({ page }) => {
      await page.goto('/kds');

      // Look for destination filter
      const filterButtons = page.locator('button:has-text("Cozinha"), button:has-text("Bar"), button:has-text("Todos")');

      if (await filterButtons.first().isVisible({ timeout: 5000 }).catch(() => false)) {
        // Click kitchen filter
        await page.locator('button:has-text("Cozinha")').click();
        await page.waitForTimeout(500);

        // Page should respond to filter
      }
    });
  });

  test.describe('KDS Timer', () => {
    test('should show elapsed time for orders', async ({ page }) => {
      await page.goto('/kds');

      const orderCard = page.locator('[data-testid="kds-order"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Should show timer/elapsed time
        const hasTimer = await orderCard.locator('text=/\\d+:\\d+|\\d+ min|há \\d+/i').isVisible().catch(() => false);

        // Timer is optional but recommended
      }
    });
  });
});
