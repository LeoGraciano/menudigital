import { test as setup, expect } from '@playwright/test';

const authFile = 'playwright/.auth/user.json';

/**
 * Authentication setup - runs before all tests
 * Logs in and saves the authentication state for reuse
 */
setup('authenticate', async ({ page }) => {
  // Go to login page
  await page.goto('/login');

  // Wait for login form to be visible
  await expect(page.locator('form')).toBeVisible();

  // Fill in credentials (using fixture test user)
  await page.fill('input[type="email"]', 'joao@bomsabor.com');
  await page.fill('input[type="password"]', 'Test@123');

  // Click login button
  await page.click('button[type="submit"]');

  // Wait for successful login - should redirect to dashboard or show user menu
  await expect(page).toHaveURL(/\/(dashboard|tables|orders)/, { timeout: 10000 });

  // Verify we're logged in by checking for auth-related elements
  // This could be a user menu, logout button, or dashboard content
  await expect(page.locator('[data-testid="user-menu"], .user-menu, nav')).toBeVisible();

  // Save authentication state
  await page.context().storageState({ path: authFile });
});
