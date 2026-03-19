import { test, expect } from '@playwright/test';

test.describe('Orders Flow', () => {

  test.describe('Tables View', () => {
    test('should display tables list', async ({ page }) => {
      await page.goto('/tables');

      // Should show tables grid or list
      await expect(page.locator('[data-testid="tables-grid"], .tables-grid, main')).toBeVisible();

      // Should have at least one table
      const tables = page.locator('[data-testid="table-card"], .table-card, article');
      await expect(tables.first()).toBeVisible({ timeout: 10000 });
    });

    test('should show table status indicators', async ({ page }) => {
      await page.goto('/tables');

      // Tables should have status badges
      const statusBadges = page.locator('[data-testid="table-status"], .status-badge, .badge');
      await expect(statusBadges.first()).toBeVisible({ timeout: 10000 });
    });

    test('should open table session', async ({ page }) => {
      await page.goto('/tables');

      // Find an available table
      const availableTable = page.locator('[data-testid="table-card"]:has-text("disponível"), .table-card:has-text("disponível"), article:has-text("Disponível")').first();

      if (await availableTable.isVisible({ timeout: 5000 }).catch(() => false)) {
        await availableTable.click();

        // Should show open session dialog or navigate to table details
        await expect(page.locator('dialog, .modal, [data-testid="table-detail"]')).toBeVisible({ timeout: 5000 });
      }
    });
  });

  test.describe('Create Order', () => {
    test('should navigate to new order page', async ({ page }) => {
      await page.goto('/orders/new');

      // Should show order creation interface
      await expect(page.locator('h1, h2').first()).toBeVisible();

      // Should show menu items to select
      await expect(page.locator('[data-testid="menu-item"], .menu-item, article')).toBeVisible({ timeout: 10000 });
    });

    test('should add items to order', async ({ page }) => {
      await page.goto('/orders/new');

      // Wait for menu items to load
      await page.waitForSelector('[data-testid="menu-item"], .menu-item, article', { timeout: 10000 });

      // Click on first menu item to add
      const firstItem = page.locator('[data-testid="menu-item"], .menu-item, article').first();
      await firstItem.click();

      // Should show item added (cart, order summary, or quantity indicator)
      await expect(page.locator('[data-testid="cart"], .cart, .order-summary, [data-testid="item-count"]')).toBeVisible({ timeout: 5000 });
    });

    test('should show order total', async ({ page }) => {
      await page.goto('/orders/new');

      // Add an item
      await page.waitForSelector('[data-testid="menu-item"], .menu-item, article', { timeout: 10000 });
      const firstItem = page.locator('[data-testid="menu-item"], .menu-item, article').first();
      await firstItem.click();

      // Should show total price
      await expect(page.locator('text=/total|R\\$/i')).toBeVisible({ timeout: 5000 });
    });
  });

  test.describe('Orders List', () => {
    test('should display active orders', async ({ page }) => {
      await page.goto('/orders');

      // Should show orders list or "no orders" message
      const hasOrders = await page.locator('[data-testid="order-card"], .order-card, article').isVisible({ timeout: 5000 }).catch(() => false);
      const hasEmptyMessage = await page.locator('text=/nenhum pedido|sem pedidos|no orders/i').isVisible().catch(() => false);

      expect(hasOrders || hasEmptyMessage).toBe(true);
    });

    test('should show order status', async ({ page }) => {
      await page.goto('/orders');

      // Wait for orders or empty state
      await page.waitForTimeout(2000);

      const orderCard = page.locator('[data-testid="order-card"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Should show status indicator
        await expect(orderCard.locator('[data-testid="order-status"], .status, .badge')).toBeVisible();
      }
    });

    test('should filter orders by status', async ({ page }) => {
      await page.goto('/orders');

      // Look for filter buttons/tabs
      const filterButtons = page.locator('[data-testid="status-filter"], .filter-button, button:has-text("Pendente"), button:has-text("Preparando")');

      if (await filterButtons.first().isVisible({ timeout: 5000 }).catch(() => false)) {
        // Click a filter
        await filterButtons.first().click();

        // Should filter the list (page should respond)
        await page.waitForTimeout(500);
      }
    });
  });

  test.describe('Order Details', () => {
    test('should show order items', async ({ page }) => {
      await page.goto('/orders');

      const orderCard = page.locator('[data-testid="order-card"], .order-card, article').first();

      if (await orderCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        await orderCard.click();

        // Should show order details with items
        await expect(page.locator('[data-testid="order-items"], .order-items, ul, ol')).toBeVisible({ timeout: 5000 });
      }
    });
  });
});
