import { test, expect } from './fixtures/block-analytics';
import type { Locator, Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import path from 'node:path';

async function upload(page: Page, ...files: string[]) {
  await page.goto('/');
  await page.locator('input[type="file"][accept*="image"]').setInputFiles(
    files.map(file => path.join(__dirname, 'fixtures', file))
  );
}

async function download(page: Page, button: Locator) {
  const pending = page.waitForEvent('download');
  await button.click();
  return readFile(await (await pending).path());
}

function zipNames(bytes: Buffer): string[] {
  const end = bytes.lastIndexOf(Buffer.from('504b0506', 'hex'));
  expect(end).toBeGreaterThanOrEqual(0);
  const count = bytes.readUInt16LE(end + 10);
  let offset = bytes.readUInt32LE(end + 16);
  const names: string[] = [];
  for (let i = 0; i < count; i++) {
    expect(bytes.readUInt32LE(offset)).toBe(0x02014b50);
    const length = bytes.readUInt16LE(offset + 28);
    names.push(bytes.toString('utf8', offset + 46, offset + 46 + length));
    offset += 46 + length + bytes.readUInt16LE(offset + 30) + bytes.readUInt16LE(offset + 32);
  }
  return names;
}

for (const format of ['JSON', 'CSV', 'Text']) {
  test(`single ${format} omits GPS when excluded`, async ({ page }) => {
    await upload(page, 'gps.jpg');
    await page.getByRole('checkbox', { name: 'GPS Location' }).uncheck();
    const text = (await download(page, page.locator(`button[title="Download ${format}"]`))).toString();
    expect(text).toContain('AuditCam');
    expect(text).not.toMatch(/GPSLatitude|GPSLongitude|40\.748|40 deg 44/);
    if (format === 'JSON') expect(JSON.parse(text)).not.toHaveProperty('gps_coords');
  });
}

test('region precision rounds exported coordinates and drops precise tags', async ({ page }) => {
  await upload(page, 'gps.jpg');
  await page.locator('select').filter({ has: page.locator('option[value="region"]') }).selectOption('region');
  const result = JSON.parse((await download(page, page.locator('button[title="Download JSON"]'))).toString());
  expect(result.gps_coords).toEqual([41, -74]);
  expect(Object.keys(result.exif_data)).not.toContain('GPSLatitude');
});

test('combined exports honor GPS and field exclusions', async ({ page }) => {
  await upload(page, 'gps.jpg', 'noexif.png');
  await page.getByRole('checkbox', { name: 'GPS Location' }).uncheck();
  await page.getByRole('button', { name: 'Deselect All' }).click();
  for (const [format, label] of [['JSON', 'combined'], ['CSV', 'table'], ['TXT', 'concat']]) {
    const text = (await download(page, page.getByRole('button', { name: `${format} (${label})` }))).toString();
    expect(text).toContain('gps.jpg');
    expect(text).not.toMatch(/AuditCam|GPSLatitude|40\.748/);
    if (format === 'JSON') expect(JSON.parse(text)[0]).not.toHaveProperty('gps_coords');
  }
});

async function expectCleanedJpegOnly(page: Page) {
  const zip = await download(page, page.getByRole('button', { name: /Download All as ZIP/i }));
  expect(zipNames(zip)).toEqual(['gps_cleaned.jpg']);
  await expect(page.getByRole('alert')).toContainText('Could not clean 1 of 2 files');
}

for (const unsupported of ['doc.pdf', 'photo.heic']) {
  test(`batch ZIP excludes ${unsupported} and reports it`, async ({ page }) => {
    await upload(page, 'gps.jpg', unsupported);
    await expectCleanedJpegOnly(page);
  });
}

for (const mimeType of ['image/heic', 'image/heif']) {
  test(`batch accepts ${mimeType} but does not archive it as cleaned`, async ({ page }) => {
    await page.goto('/');
    const fixtures = path.join(__dirname, 'fixtures');
    await page.locator('input[type="file"][accept*="image"]').setInputFiles([
      { name: 'gps.jpg', mimeType: 'image/jpeg', buffer: await readFile(path.join(fixtures, 'gps.jpg')) },
      { name: 'photo.heic', mimeType, buffer: await readFile(path.join(fixtures, 'photo.heic')) },
    ]);
    await expect(page.getByRole('button', { name: /Download All as ZIP/i })).toBeVisible();
    await expectCleanedJpegOnly(page);
  });
}
