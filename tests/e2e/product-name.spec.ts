import { test, expect } from './fixtures/block-analytics';

const NAME = 'Image Metadata Extractor';

test('the heading and title name the product before and after the app loads', async ({ page }) => {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route('**/*.wasm', async (route) => {
    await held;
    await route.continue();
  });

  await page.goto('/', { waitUntil: 'commit' });
  await expect(page.locator('h1')).toHaveText(NAME);
  await expect(page).toHaveTitle(new RegExp(`^${NAME}`));
  await expect(page.getByTestId('app-title')).toHaveCount(0);

  release();
  await expect(page.getByTestId('app-title')).toHaveText(NAME);
  await expect(page).toHaveTitle(new RegExp(`^${NAME}`));
  await expect(page.locator('footer')).toContainText(`© 2024 ${NAME}`);
});
