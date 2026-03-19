import { test, expect } from '@playwright/test';

test.describe('Authentication', () => {

  test.describe('Login Flow', () => {
    // Use fresh context without saved auth for login tests
    test.use({ storageState: { cookies: [], origins: [] } });

    test('should display login page', async ({ page }) => {
      await page.goto('/login');

      // Check page elements
      await expect(page.locator('h1, h2').first()).toContainText(/login|entrar|acessar/i);
      await expect(page.locator('input[type="email"]')).toBeVisible();
      await expect(page.locator('input[type="password"]')).toBeVisible();
      await expect(page.locator('button[type="submit"]')).toBeVisible();
    });

    test('should show error for invalid credentials', async ({ page }) => {
      await page.goto('/login');

      // Fill invalid credentials
      await page.fill('input[type="email"]', 'invalid@test.com');
      await page.fill('input[type="password"]', 'wrongpassword');
      await page.click('button[type="submit"]');

      // Should show error message
      await expect(page.locator('.error, [role="alert"], .text-red-500, .text-red-600')).toBeVisible({ timeout: 5000 });
    });

    test('should login successfully with valid credentials', async ({ page }) => {
      await page.goto('/login');

      // Fill valid credentials (fixture user)
      await page.fill('input[type="email"]', 'joao@bomsabor.com');
      await page.fill('input[type="password"]', 'Test@123');
      await page.click('button[type="submit"]');

      // Should redirect after login
      await expect(page).not.toHaveURL('/login', { timeout: 10000 });

      // Should be on authenticated page
      await expect(page).toHaveURL(/\/(dashboard|tables|orders|admin)/);
    });

    test('should redirect unauthenticated users to login', async ({ page }) => {
      // Try to access protected route
      await page.goto('/dashboard');

      // Should redirect to login
      await expect(page).toHaveURL(/\/login/);
    });
  });

  test.describe('Logout Flow', () => {
    test('should logout successfully', async ({ page }) => {
      // Start on authenticated page
      await page.goto('/dashboard');

      // Find and click logout (could be in menu or directly visible)
      const logoutButton = page.locator('button:has-text("Sair"), button:has-text("Logout"), [data-testid="logout"]');

      // If logout is in a dropdown menu, open it first
      const userMenu = page.locator('[data-testid="user-menu"], .user-menu');
      if (await userMenu.isVisible()) {
        await userMenu.click();
      }

      await logoutButton.click();

      // Should redirect to login
      await expect(page).toHaveURL(/\/login/, { timeout: 5000 });
    });
  });

  test.describe('Password Validation', () => {
    test.use({ storageState: { cookies: [], origins: [] } });

    test('should require email and password', async ({ page }) => {
      await page.goto('/login');

      // Try to submit empty form
      await page.click('button[type="submit"]');

      // Form should not submit (still on login page)
      await expect(page).toHaveURL(/\/login/);

      // HTML5 validation or custom error should appear
      const emailInput = page.locator('input[type="email"]');
      const isInvalid = await emailInput.evaluate((el: HTMLInputElement) => !el.validity.valid);
      expect(isInvalid).toBe(true);
    });
  });
});
