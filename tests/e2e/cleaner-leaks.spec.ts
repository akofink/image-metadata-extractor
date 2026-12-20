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

const SVG_NOTE =
  'Cleaning an SVG removes its <title>, <desc> and <metadata> elements, so the cleaned file loses its text description.';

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

  test('SVG loses titles and descriptions, and the page says so', async ({ page }) => {
    const cleaned = await cleanSvg(
      page,
      '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" role="img" aria-label="square">' +
        '<title>SECRET-TITLE</title><desc>SECRET-DESC</desc>' +
        '<g><metadata>SECRET-METADATA</metadata><rect width="10" height="10"><title>SECRET-NESTED</title></rect></g></svg>',
    );

    expect(cleaned).not.toMatch(/SECRET|<title|<desc|<metadata/);
    expect(cleaned).toContain('role="img" aria-label="square"');
    await expect(page.getByText(SVG_NOTE)).toBeVisible();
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

test.describe('Cleaned photos stay upright', () => {
  test('a sideways JPEG displays the same after cleaning', async ({ page }) => {
    await page.goto('/');
    // A 64x32 JPEG from the browser, plus an EXIF block asking for a quarter turn.
    const flat = Buffer.from(
      await page.evaluate(() => {
        const canvas = document.createElement('canvas');
        canvas.width = 64;
        canvas.height = 32;
        return canvas.toDataURL('image/jpeg').split(',')[1];
      }),
      'base64',
    );
    const exif = Buffer.from(
      'ffe1002245786966000049492a00080000000100120103000100000006000000' + '00000000',
      'hex',
    );
    const cleaned = await cleanUpload(
      page,
      'portrait.jpg',
      'image/jpeg',
      Buffer.concat([flat.subarray(0, 2), exif, flat.subarray(2)]),
    );

    const rendered = await page.evaluate(async (base64) => {
      const image = new Image();
      image.src = `data:image/jpeg;base64,${base64}`;
      await image.decode();
      return [image.naturalWidth, image.naturalHeight];
    }, cleaned.toString('base64'));
    expect(rendered).toEqual([32, 64]);
  });
});

test('a cleaned SVG downloads as image/svg+xml', async ({ page }) => {
  await page.addInitScript(() => {
    const create = URL.createObjectURL.bind(URL);
    (window as any).blobTypes = [];
    URL.createObjectURL = (blob) => {
      (window as any).blobTypes.push((blob as Blob).type);
      return create(blob);
    };
    delete (window as any).showSaveFilePicker;
  });
  await cleanSvg(page, '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>\n');
  expect(await page.evaluate(() => (window as any).blobTypes.at(-1))).toBe('image/svg+xml');
});

test('the batch cleaner also says what SVG cleaning removes', async ({ page }) => {
  await page.goto('/');
  await page
    .locator('input[type="file"][accept*="image"]')
    .setInputFiles(['gps.jpg', 'exif.png'].map((name) => path.join(__dirname, 'fixtures', name)));
  await expect(page.getByText(SVG_NOTE)).toHaveCount(2);
});
