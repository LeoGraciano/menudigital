# Menu Digital - E2E Tests

End-to-end tests using [Playwright](https://playwright.dev/).

## Setup

```bash
cd e2e
npm install
npx playwright install
```

## Running Tests

```bash
# Run all tests
npm test

# Run with UI
npm run test:ui

# Run in headed mode (see browser)
npm run test:headed

# Run specific test file
npx playwright test tests/auth.spec.ts

# Run tests in debug mode
npm run test:debug
```

## Test Structure

```
e2e/
├── tests/
│   ├── auth.setup.ts      # Authentication setup (runs first)
│   ├── auth.spec.ts       # Login/logout tests
│   ├── public-menu.spec.ts # Public menu (SSR) tests
│   ├── orders.spec.ts     # Orders flow tests
│   ├── cashier.spec.ts    # Cashier module tests
│   ├── admin.spec.ts      # Admin module tests
│   └── kds.spec.ts        # KDS tests
├── playwright/
│   └── .auth/             # Saved auth state (gitignored)
├── playwright.config.ts   # Playwright configuration
└── package.json
```

## Test Users (Fixtures)

| Role | Email | Password |
|------|-------|----------|
| Restaurant Manager | joao@bomsabor.com | Test@123 |
| Pub Manager | patrick@pubirlandes.com | Test@123 |
| Super Admin | admin@menudigital.com | Test@123 |

## Writing Tests

### Test with Authentication

Tests automatically use saved authentication state from `auth.setup.ts`:

```typescript
import { test, expect } from '@playwright/test';

test('authenticated test', async ({ page }) => {
  await page.goto('/dashboard');
  // User is already logged in
});
```

### Test without Authentication

For testing login/public pages:

```typescript
test.describe('Public pages', () => {
  test.use({ storageState: { cookies: [], origins: [] } });
  
  test('login page', async ({ page }) => {
    await page.goto('/login');
    // User is not authenticated
  });
});
```

## Generating Tests

Use Playwright's codegen to generate tests:

```bash
npm run codegen
```

This opens a browser where you can interact with the app and Playwright generates the test code.

## Reports

After running tests, view the HTML report:

```bash
npm run test:report
```

## CI Integration

Tests are configured to run in CI with:
- Single worker (sequential)
- 2 retries on failure
- Screenshots and traces on failure

See `.github/workflows/ci.yml` for CI configuration.
