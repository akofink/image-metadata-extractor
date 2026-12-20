import { test, expect } from './fixtures/block-analytics';
import type { Page } from '@playwright/test';
import path from 'path';

const gps = path.join(__dirname, 'fixtures', 'gps.jpg');

async function open(page: Page, file?: string) {
  await page.goto('/');
  await page.getByTestId('upload-images-button').waitFor();
  if (file) {
    await page.locator('input[type="file"][accept*="image"]').setInputFiles(file);
    await expect(page.getByRole('heading', { name: 'File Information' })).toBeVisible();
  }
}

async function violations(page: Page) {
  await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
  return page.evaluate(async () => {
    const results = await (window as any).axe.run(document, {
      runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'],
    });
    return results.violations.map(
      (v: any) => `${v.id}: ${v.nodes.map((n: any) => n.target.join(' ')).join(', ')}`,
    );
  });
}

test.describe('Accessibility checks', () => {
  for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(colorScheme, () => {
      test.use({ colorScheme });

      test('the empty page has no axe violations', async ({ page }) => {
        await open(page);
        expect(await violations(page)).toEqual([]);
      });

      test('a loaded photo has no axe violations', async ({ page }) => {
        await open(page, gps);
        expect(await violations(page)).toEqual([]);
      });

      test('a batch of photos has no axe violations', async ({ page }) => {
        await open(page);
        await page.locator('input[type="file"][accept*="image"]').setInputFiles([gps, gps]);
        await expect(page.getByText('Image 1 of 2')).toBeVisible();
        expect(await violations(page)).toEqual([]);
      });
    });
  }
});

test.describe('Keyboard access to overlays', () => {
  const imageView = (page: Page) => page.getByRole('dialog', { name: 'Image view' });
  const palette = (page: Page) => page.getByRole('dialog', { name: 'Command palette' });

  test('the preview opens from the keyboard and Escape closes it', async ({ page }) => {
    await open(page, gps);
    await page.getByRole('button', { name: 'Expand image' }).focus();
    await page.keyboard.press('Enter');
    await expect(imageView(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(imageView(page)).toBeHidden();
  });

  test('Tab stays in the command palette and Escape still closes it', async ({ page }) => {
    await open(page, gps);
    await page.keyboard.press('Control+k');
    const input = page.getByPlaceholder('Type a command...');
    await expect(input).toBeFocused();
    for (let i = 0; i < 3; i++) await page.keyboard.press('Tab');
    await expect(input).toBeFocused();
    // A click on the palette's padding takes focus off the input.
    await palette(page).click({ position: { x: 4, y: 4 } });
    await page.keyboard.press('Escape');
    await expect(palette(page)).toBeHidden();
  });

  test('the selected command stays in view', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await open(page, gps);
    await page.keyboard.press('Control+k');
    await expect(page.getByPlaceholder('Type a command...')).toBeFocused();
    for (let i = 0; i < 20; i++) await page.keyboard.press('ArrowDown');
    await expect(page.getByText('Copy Text to Clipboard', { exact: true })).toBeInViewport({
      ratio: 1,
    });
  });
});
