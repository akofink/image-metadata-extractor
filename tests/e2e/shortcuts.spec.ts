import { test, expect } from './fixtures/block-analytics';
import type { Page } from '@playwright/test';
import { readFile } from 'fs/promises';
import path from 'path';

/**
 * Global keyboard shortcut E2E tests.
 */

const fieldCheckboxes = (page: Page) => page.locator('input[type="checkbox"]:checked');
const expandedImage = (page: Page) => page.locator('img[style*="max-width: 90%"]');
const storedPreferences = (page: Page) =>
  page.evaluate(() => localStorage.getItem('file_metadata_extractor_preferences'));

test.describe('Keyboard shortcuts and focused controls', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await page
      .locator('input[type="file"][accept*="image"]')
      .setInputFiles(path.join(__dirname, 'fixtures', 'with-metadata.jpg'));
    await expect(page.getByRole('button', { name: /Save Current Selection/ })).toBeVisible({
      timeout: 10000,
    });
  });

  test('text fields receive ? instead of toggling explanations', async ({ page }) => {
    await page.getByRole('button', { name: /Save Current Selection/ }).click();
    for (const placeholder of [/Profile name/, /Description \(optional\)/]) {
      const field = page.getByPlaceholder(placeholder);
      await field.pressSequentially('why?');
      await expect(field).toHaveValue('why?');
    }

    await page.keyboard.press('Control+k');
    const search = page.getByPlaceholder('Type a command...');
    await expect(search).toBeFocused();
    await search.pressSequentially('what?');
    await expect(search).toHaveValue('what?');

    expect(await storedPreferences(page)).toBeNull();
  });

  test('Ctrl+A and Ctrl+D in a text field leave the field selection alone', async ({ page }) => {
    const total = await fieldCheckboxes(page).count();
    await page.keyboard.press('Control+d');
    await expect.poll(() => fieldCheckboxes(page).count()).toBeLessThan(total);
    const deselected = await fieldCheckboxes(page).count();

    await page.getByRole('button', { name: /Save Current Selection/ }).click();
    const name = page.getByPlaceholder(/Profile name/);
    await name.focus();
    await page.keyboard.press('Control+a');
    await expect.poll(() => fieldCheckboxes(page).count()).toBe(deselected);

    await page.locator('body').click({ position: { x: 1, y: 1 } });
    await page.keyboard.press('Control+a');
    await expect.poll(() => fieldCheckboxes(page).count()).toBe(total);

    await name.focus();
    await page.keyboard.press('Control+d');
    // Give a wrongly handled shortcut time to re-render before asserting.
    await page.waitForTimeout(250);
    expect(await fieldCheckboxes(page).count()).toBe(total);
  });

  test('a select or contenteditable target keeps its keys', async ({ page }) => {
    await page.evaluate(() => {
      const editor = document.createElement('div');
      editor.contentEditable = 'true';
      editor.id = 'editor';
      const picker = document.createElement('select');
      picker.id = 'picker';
      picker.add(new Option('one'));
      document.body.append(editor, picker);
    });
    await page.locator('#editor').pressSequentially('a? b');
    await expect(page.locator('#editor')).toHaveText(/a\?\sb/);

    await page.locator('#picker').focus();
    await page.keyboard.press('?');
    await page.waitForTimeout(250);

    expect(await storedPreferences(page)).toBeNull();
    await expect(expandedImage(page)).toHaveCount(0);
  });

  test('Space on a focused button presses the button, not the image view', async ({ page }) => {
    const themeButton = page.getByTitle('Switch to dark mode');
    await themeButton.focus();
    await page.keyboard.press(' ');

    await expect(page.getByTitle('Switch to light mode')).toBeVisible();
    await expect(expandedImage(page)).toHaveCount(0);
  });

  test('shortcuts still work after ticking a checkbox', async ({ page }) => {
    const total = await fieldCheckboxes(page).count();
    await fieldCheckboxes(page).first().click();
    await expect.poll(() => fieldCheckboxes(page).count()).toBeLessThan(total);

    await page.keyboard.press('Control+a');
    await expect.poll(() => fieldCheckboxes(page).count()).toBe(total);

    await page.keyboard.press('?');
    await expect.poll(() => storedPreferences(page)).toContain('show_explanations');
  });

  test('Space toggles the image view when nothing is focused', async ({ page }) => {
    await page.keyboard.press(' ');
    await expect(expandedImage(page)).toHaveCount(1);
    await page.keyboard.press(' ');
    await expect(expandedImage(page)).toHaveCount(0);
  });
});

test.describe('Export and copy shortcuts', () => {
  test.beforeEach(async ({ page }) => {
    // Record clipboard writes; reading the real clipboard needs browser permissions.
    await page.addInitScript(() => {
      const writes: string[] = [];
      Object.assign(window, { clipboardWrites: writes });
      Object.defineProperty(navigator, 'clipboard', {
        value: { writeText: async (text: string) => void writes.push(text) },
      });
    });
    await page.goto('/');
    await page
      .locator('input[type="file"][accept*="image"]')
      .setInputFiles(path.join(__dirname, 'fixtures', 'with-metadata.jpg'));
    await expect(page.getByRole('button', { name: /Save Current Selection/ })).toBeVisible({
      timeout: 10000,
    });
  });

  const formats = [
    { key: '1', extension: 'json', marker: '"exif_data"' },
    { key: '2', extension: 'csv', marker: 'Property,Value' },
    { key: '3', extension: 'txt', marker: 'FILE INFORMATION' },
  ];

  for (const { key, extension, marker } of formats) {
    test(`Ctrl+${key} downloads ${extension}`, async ({ page }) => {
      const pending = page.waitForEvent('download', { timeout: 5000 });
      await page.keyboard.press(`Control+${key}`);
      const download = await pending;

      expect(download.suggestedFilename()).toBe(`with-metadata.jpg_filtered_metadata.${extension}`);
      expect(await readFile(await download.path(), 'utf8')).toContain(marker);
    });

    test(`Ctrl+Shift+${key} copies ${extension}`, async ({ page }) => {
      await page.keyboard.press(`Control+Shift+Digit${key}`);

      await expect
        .poll(() => page.evaluate(() => (window as any).clipboardWrites.join('')))
        .toContain(marker);
    });
  }

  test('export shortcuts follow the current field selection', async ({ page }) => {
    const exportCsv = async () => {
      const pending = page.waitForEvent('download', { timeout: 5000 });
      await page.keyboard.press('Control+2');
      return readFile(await (await pending).path(), 'utf8');
    };
    const before = await exportCsv();

    await page.keyboard.press('Control+d');
    await expect.poll(async () => (await exportCsv()).length).toBeLessThan(before.length);
  });
});
