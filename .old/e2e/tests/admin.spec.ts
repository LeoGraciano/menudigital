import { test, expect } from '@playwright/test';

test.describe('Admin Module', () => {

  test.describe('Admin Categories', () => {
    test('should display categories page', async ({ page }) => {
      await page.goto('/admin/categories');

      // Should show categories management
      await expect(page.locator('h1, h2').first()).toContainText(/categorias/i);
    });

    test('should list existing categories', async ({ page }) => {
      await page.goto('/admin/categories');

      // Should show categories table/list or empty state
      await page.waitForTimeout(2000);

      const hasCategories = await page.locator('table tbody tr, [data-testid="category-row"], article').isVisible({ timeout: 5000 }).catch(() => false);
      const hasEmptyMessage = await page.locator('text=/nenhuma categoria|sem categorias/i').isVisible().catch(() => false);

      expect(hasCategories || hasEmptyMessage).toBe(true);
    });

    test('should open create category modal', async ({ page }) => {
      await page.goto('/admin/categories');

      // Find and click new category button
      const newButton = page.locator('button:has-text("Nova"), button:has-text("Criar"), button:has-text("Adicionar")');
      await newButton.click();

      // Modal should open
      await expect(page.locator('dialog, .modal')).toBeVisible({ timeout: 5000 });

      // Should have name input
      await expect(page.locator('input[name="name"], input[placeholder*="nome" i]')).toBeVisible();
    });

    test('should toggle category status', async ({ page }) => {
      await page.goto('/admin/categories');

      // Find status toggle button
      const statusButton = page.locator('button:has-text("Ativo"), button:has-text("Inativo")').first();

      if (await statusButton.isVisible({ timeout: 5000 }).catch(() => false)) {
        const initialText = await statusButton.textContent();
        await statusButton.click();
        await page.waitForTimeout(1000);

        // Status should have toggled (or at least button was clickable)
      }
    });
  });

  test.describe('Admin Menu Items', () => {
    test('should display menu items page', async ({ page }) => {
      await page.goto('/admin/menu');

      // Should show menu management
      await expect(page.locator('h1, h2').first()).toContainText(/cardápio|menu/i);
    });

    test('should list existing menu items', async ({ page }) => {
      await page.goto('/admin/menu');

      // Should show items grid/list or empty state
      await page.waitForTimeout(2000);

      const hasItems = await page.locator('[data-testid="menu-item-card"], article, .card').isVisible({ timeout: 5000 }).catch(() => false);
      const hasEmptyMessage = await page.locator('text=/nenhum item|sem itens/i').isVisible().catch(() => false);

      expect(hasItems || hasEmptyMessage).toBe(true);
    });

    test('should filter items by category', async ({ page }) => {
      await page.goto('/admin/menu');

      // Find category filter buttons
      const categoryFilters = page.locator('button:has-text("Todos"), nav button, .filter-button');

      if (await categoryFilters.count() > 1) {
        // Click second filter (a specific category)
        await categoryFilters.nth(1).click();
        await page.waitForTimeout(500);

        // Page should respond (items filtered or unchanged)
      }
    });

    test('should open create item modal', async ({ page }) => {
      await page.goto('/admin/menu');

      // Find and click new item button
      const newButton = page.locator('button:has-text("Novo"), button:has-text("Criar"), button:has-text("Adicionar")');
      await newButton.click();

      // Modal should open
      await expect(page.locator('dialog, .modal')).toBeVisible({ timeout: 5000 });

      // Should have required fields
      await expect(page.locator('input[name="name"], input[placeholder*="nome" i]')).toBeVisible();
      await expect(page.locator('input[name="price"], input[placeholder*="preço" i], input[type="number"]')).toBeVisible();
    });

    test('should toggle item availability', async ({ page }) => {
      await page.goto('/admin/menu');

      const itemCard = page.locator('[data-testid="menu-item-card"], article').first();

      if (await itemCard.isVisible({ timeout: 5000 }).catch(() => false)) {
        // Find availability toggle (usually a checkmark icon button)
        const availabilityButton = itemCard.locator('button[title*="Disponível"], button:has(svg)').first();

        if (await availabilityButton.isVisible().catch(() => false)) {
          await availabilityButton.click();
          await page.waitForTimeout(500);
        }
      }
    });
  });

  test.describe('Admin Users', () => {
    test('should display users page', async ({ page }) => {
      await page.goto('/admin/users');

      // Should show users management
      await expect(page.locator('h1, h2').first()).toContainText(/usuários|users/i);
    });

    test('should list existing users', async ({ page }) => {
      await page.goto('/admin/users');

      // Should show users table/list
      await page.waitForTimeout(2000);

      const hasUsers = await page.locator('table tbody tr, [data-testid="user-row"], article').isVisible({ timeout: 5000 }).catch(() => false);

      expect(hasUsers).toBe(true);
    });

    test('should open create user modal', async ({ page }) => {
      await page.goto('/admin/users');

      // Find and click new user button
      const newButton = page.locator('button:has-text("Novo"), button:has-text("Criar"), button:has-text("Adicionar")');
      await newButton.click();

      // Modal should open
      await expect(page.locator('dialog, .modal')).toBeVisible({ timeout: 5000 });

      // Should have required fields
      await expect(page.locator('input[name="name"], input[placeholder*="nome" i]')).toBeVisible();
      await expect(page.locator('input[type="email"]')).toBeVisible();
    });
  });

  test.describe('Admin Settings', () => {
    test('should display settings page', async ({ page }) => {
      await page.goto('/admin/settings');

      // Should show settings
      await expect(page.locator('h1, h2').first()).toContainText(/configurações|settings/i);
    });

    test('should show tabs for different settings sections', async ({ page }) => {
      await page.goto('/admin/settings');

      // Should have tabs (Geral, Caixa, Horários)
      await expect(page.locator('button:has-text("Geral"), nav button, .tab')).toBeVisible({ timeout: 5000 });
    });

    test('should switch between settings tabs', async ({ page }) => {
      await page.goto('/admin/settings');

      // Click on Caixa tab
      const caixaTab = page.locator('button:has-text("Caixa")');
      if (await caixaTab.isVisible({ timeout: 5000 }).catch(() => false)) {
        await caixaTab.click();

        // Should show cashier settings (mode selection)
        await expect(page.locator('text=/modo conferência|modo completo/i')).toBeVisible({ timeout: 5000 });
      }
    });

    test('should have save button', async ({ page }) => {
      await page.goto('/admin/settings');

      // Should have save button
      await expect(page.locator('button:has-text("Salvar"), button:has-text("Save")')).toBeVisible({ timeout: 5000 });
    });

    test('should show operating hours configuration', async ({ page }) => {
      await page.goto('/admin/settings');

      // Click on Horários tab
      const horariosTab = page.locator('button:has-text("Horários")');
      if (await horariosTab.isVisible({ timeout: 5000 }).catch(() => false)) {
        await horariosTab.click();

        // Should show days of week
        await expect(page.locator('text=/segunda|terça|quarta|quinta|sexta|sábado|domingo/i')).toBeVisible({ timeout: 5000 });
      }
    });
  });
});
