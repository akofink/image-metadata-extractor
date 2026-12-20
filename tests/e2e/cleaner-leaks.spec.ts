import { test, expect } from './fixtures/block-analytics';
import type { Page } from '@playwright/test';
import { readFile } from 'fs/promises';
import path from 'path';

async function cleanUpload(page: Page, name: string, mimeType: string, buffer: Buffer) {
  await page.goto('/');
  await page.locator('input[type="file"][accept*="image"]').setInputFiles({ name, mimeType, buffer });
  await expect(page.locator(`text=${name}`)).toBeVisible();
  const download = page.waitForEvent('download');
  await page.getByTestId('clean-button').click();
  return readFile(await (await download).path());
}

const cleanSvg = (page: Page, svg: string) =>
  cleanUpload(page, 'art.svg', 'image/svg+xml', Buffer.from(svg)).then(String);

test.describe('Cleaned files hold no metadata', () => {
  test('SVG stays valid and loses everything inside metadata', async ({ page }) => {
    const cleaned = await cleanSvg(
      page,
      '<svg xmlns="http://www.w3.org/2000/svg" xmlns:dc="http://purl.org/dc/elements/1.1/" width="10" height="10">\n' +
        '  <metadata>\n    <author>SECRET-AUTHOR</author>\n  </metadata>\n' +
        '  <rect width="10" height="10"/>\n</svg>\n',
    );

    expect(cleaned).not.toContain('SECRET-AUTHOR');
    const root = await page.evaluate(
      (text) => new DOMParser().parseFromString(text, 'image/svg+xml').documentElement.tagName,
      cleaned,
    );
    expect(root).toBe('svg');
  });

  test('SVG without metadata downloads unchanged', async ({ page }) => {
    const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>\n';
    expect(await cleanSvg(page, svg)).toBe(svg);
  });

  test('JPEG loses its comment and appended data', async ({ page }) => {
    const base = await readFile(path.join(__dirname, 'fixtures', 'simple.jpg'));
    const comment = Buffer.concat([Buffer.from([0xff, 0xfe, 0x00, 0x10]), Buffer.from('SECRET-COMMENT')]);
    const cleaned = await cleanUpload(
      page,
      'shot.jpg',
      'image/jpeg',
      Buffer.concat([base.subarray(0, 2), comment, base.subarray(2), Buffer.from('SECRET-TRAILER')]),
    );

    expect(cleaned.includes('SECRET')).toBe(false);
    expect(cleaned.subarray(-2)).toEqual(Buffer.from([0xff, 0xd9]));
  });
});
