import { test, expect } from './fixtures/block-analytics';
import type { Page } from '@playwright/test';

const toDark = (page: Page) => page.locator('button[title="Switch to dark mode"]');
const toLight = (page: Page) => page.locator('button[title="Switch to light mode"]');

test.describe('with a dark system theme', () => {
  test.use({ colorScheme: 'dark' });

  test('the first visit is dark, and nothing is stored until the user chooses', async ({ page }) => {
    await page.goto('/');
    await expect(toLight(page)).toBeVisible();
    expect(await page.evaluate(() => localStorage.getItem('theme'))).toBeNull();
  });
});

test.describe('with a light system theme', () => {
  test.use({ colorScheme: 'light' });

  test('a chosen theme survives a reload', async ({ page }) => {
    await page.goto('/');
    await toDark(page).click();
    await expect(toLight(page)).toBeVisible();
    await page.reload();
    await expect(toLight(page)).toBeVisible();
  });
});
