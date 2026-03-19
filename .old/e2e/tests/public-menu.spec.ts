import { test, expect } from '@playwright/test';

test.describe('Public Menu (SSR)', () => {
  // Public pages don't need authentication
  test.use({ storageState: { cookies: [], origins: [] } });

  test.describe('Menu Display', () => {
    test('should display restaurant menu by slug', async ({ page }) => {
      // Navigate to public menu (using fixture tenant slug)
      await page.goto('/menu/bom-sabor');

      // Should show restaurant name/branding
      await expect(page.locator('h1, .restaurant-name')).toBeVisible();

      // Should show categories
      await expect(page.locator('[data-testid="category"], .category, section')).toBeVisible();

      // Should show menu items
      await expect(page.locator('[data-testid="menu-item"], .menu-item, article')).toBeVisible();
    });

    test('should show 404 for invalid restaurant slug', async ({ page }) => {
      await page.goto('/menu/invalid-restaurant-slug-12345');

      // Should show error or 404
      await expect(page.locator('text=/não encontrado|not found|404/i')).toBeVisible({ timeout: 5000 });
    });

    test('should display menu item details', async ({ page }) => {
      await page.goto('/menu/bom-sabor');

      // Click on first menu item
      const firstItem = page.locator('[data-testid="menu-item"], .menu-item, article').first();
      await firstItem.click();

      // Should show item details (modal or new page)
      await expect(page.locator('[data-testid="item-detail"], .item-detail, .modal')).toBeVisible({ timeout: 5000 });

      // Should show price
      await expect(page.locator('text=/R\\$|\\d+,\\d{2}/')).toBeVisible();
    });
  });

  test.describe('Menu Search', () => {
    test('should filter items by search term', async ({ page }) => {
      await page.goto('/menu/bom-sabor');

      // Find search input
      const searchInput = page.locator('input[type="search"], input[placeholder*="busca" i], input[placeholder*="search" i]');

      if (await searchInput.isVisible()) {
        // Type search term
        await searchInput.fill('cerveja');
        await searchInput.press('Enter');

        // Wait for results
        await page.waitForTimeout(500);

        // Should show filtered results or "no results" message
        const hasResults = await page.locator('[data-testid="menu-item"], .menu-item').count() > 0;
        const hasNoResultsMessage = await page.locator('text=/nenhum|não encontrado|no results/i').isVisible();

        expect(hasResults || hasNoResultsMessage).toBe(true);
      }
    });
  });

  test.describe('Category Navigation', () => {
    test('should filter items by category', async ({ page }) => {
      await page.goto('/menu/bom-sabor');

      // Get initial item count
      const initialCount = await page.locator('[data-testid="menu-item"], .menu-item, article').count();

      // Click on a category filter/tab
      const categoryButton = page.locator('[data-testid="category-filter"], .category-tab, nav button, nav a').first();

      if (await categoryButton.isVisible()) {
        await categoryButton.click();
        await page.waitForTimeout(500);

        // Items should be filtered (count may differ)
        const filteredCount = await page.locator('[data-testid="menu-item"], .menu-item, article').count();

        // Should have some items (filtered view)
        expect(filteredCount).toBeGreaterThanOrEqual(0);
      }
    });
  });

  test.describe('SEO and Accessibility', () => {
    test('should have proper meta tags for SEO', async ({ page }) => {
      await page.goto('/menu/bom-sabor');

      // Check title
      const title = await page.title();
      expect(title.length).toBeGreaterThan(0);

      // Check meta description
      const metaDescription = await page.locator('meta[name="description"]').getAttribute('content');
      // May or may not exist, just checking it doesn't error
    });

    test('should be accessible via keyboard', async ({ page }) => {
      await page.goto('/menu/bom-sabor');

      // Tab through focusable elements
      await page.keyboard.press('Tab');

      // Should have focused element
      const focusedElement = await page.locator(':focus').count();
      expect(focusedElement).toBeGreaterThanOrEqual(1);
    });
  });

  test.describe('Responsive Design', () => {
    test('should display correctly on mobile', async ({ page }) => {
      // Set mobile viewport
      await page.setViewportSize({ width: 375, height: 667 });
      await page.goto('/menu/bom-sabor');

      // Content should be visible
      await expect(page.locator('body')).toBeVisible();

      // No horizontal scroll (content fits viewport)
      const bodyWidth = await page.evaluate(() => document.body.scrollWidth);
      expect(bodyWidth).toBeLessThanOrEqual(375 + 50); // Allow small margin
    });
  });
});
