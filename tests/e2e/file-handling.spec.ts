import { test, expect } from './fixtures/block-analytics';
import type { Page } from '@playwright/test';
import { readFile } from 'fs/promises';
import path from 'path';
import { crc32 } from 'zlib';

const fixture = (name: string) => path.join(__dirname, 'fixtures', name);
const imageInput = (page: Page) => page.locator('input[type="file"][accept*="image"]');
const zipInput = (page: Page) => page.locator('input[type="file"][accept*=".zip"]');

/** A ZIP with stored (uncompressed) entries. */
function zip(entries: [string, Buffer][]): Buffer {
  const locals: Buffer[] = [];
  const directory: Buffer[] = [];
  let offset = 0;
  for (const [name, data] of entries) {
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt32LE(crc32(data), 14);
    local.writeUInt32LE(data.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(name.length, 26);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    local.copy(central, 16, 14, 28);
    central.writeUInt32LE(offset, 42);
    locals.push(local, Buffer.from(name), data);
    directory.push(central, Buffer.from(name));
    offset += 30 + name.length + data.length;
  }
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(Buffer.concat(directory).length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, ...directory, end]);
}

/** A 4x3 RGB TIFF. */
function tiff(): Buffer {
  const pixels = Buffer.alloc(36, 0x80);
  const tags: [number, number, number, number][] = [
    [256, 3, 1, 4], [257, 3, 1, 3], [258, 3, 3, 0], [259, 3, 1, 1], [262, 3, 1, 2],
    [273, 4, 1, 0], [277, 3, 1, 3], [278, 3, 1, 3], [279, 4, 1, 36],
  ];
  const bitsAt = 8 + 2 + tags.length * 12 + 4;
  tags[2][3] = bitsAt;
  tags[5][3] = bitsAt + 6;
  const head = Buffer.alloc(bitsAt + 6);
  head.write('II*\0', 0);
  head.writeUInt32LE(8, 4);
  head.writeUInt16LE(tags.length, 8);
  tags.forEach(([tag, type, count, value], i) => {
    const at = 10 + i * 12;
    head.writeUInt16LE(tag, at);
    head.writeUInt16LE(type, at + 2);
    head.writeUInt32LE(count, at + 4);
    head.writeUInt32LE(value, at + 8);
  });
  [8, 8, 8].forEach((bits, i) => head.writeUInt16LE(bits, bitsAt + i * 2));
  return Buffer.concat([head, pixels]);
}

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('upload-images-button').waitFor();
});

test('a later successful ZIP import clears an earlier error', async ({ page }) => {
  await imageInput(page).setInputFiles({ name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('x') });
  await expect(page.getByText('Unsupported file type')).toBeVisible();
  await zipInput(page).setInputFiles({
    name: 'ok.zip',
    mimeType: 'application/zip',
    buffer: zip([['gps.jpg', await readFile(fixture('gps.jpg'))]]),
  });
  await expect(page.getByText('gps.jpg').first()).toBeVisible();
  await expect(page.getByText('Unsupported file type')).toBeHidden();
  // Another archive can still be imported.
  const chooser = page.waitForEvent('filechooser');
  await page.getByRole('button', { name: /ZIP Archive/ }).click();
  await chooser;
});

test('a damaged image says it cannot be shown', async ({ page }) => {
  await imageInput(page).setInputFiles({
    name: 'broken.jpg',
    mimeType: 'image/jpeg',
    buffer: Buffer.from('\xff\xd8 this is not a jpeg', 'latin1'),
  });
  await expect(page.getByText(/could not decode this file/)).toBeVisible();
});

test('a TIFF shows its dimensions and no broken preview', async ({ page, browserName }) => {
  test.skip(browserName === 'webkit', 'Safari can draw TIFF');
  await imageInput(page).setInputFiles({ name: 'photo.tif', mimeType: 'image/tiff', buffer: tiff() });
  await expect(page.getByText('4x3 pixels')).toBeVisible();
  await expect(page.getByText(/could not decode this file/)).toBeVisible();
  await expect(page.getByRole('img', { name: 'photo.tif' })).toHaveCount(0);
});

test('cleaning an already clean photo downloads it', async ({ page }) => {
  const clean = async () => {
    const download = page.waitForEvent('download');
    await page.getByTestId('clean-button').click();
    return readFile(await (await download).path());
  };
  await imageInput(page).setInputFiles(fixture('gps.jpg'));
  const first = await clean();
  await imageInput(page).setInputFiles({ name: 'again.jpg', mimeType: 'image/jpeg', buffer: first });
  await expect(page.getByText('again.jpg').first()).toBeVisible();
  expect(await clean()).toEqual(first);
});

test('macOS resource entries are not imported as images', async ({ page }) => {
  const photo = await readFile(fixture('gps.jpg'));
  await zipInput(page).setInputFiles({
    name: 'mac.zip',
    mimeType: 'application/zip',
    buffer: zip([
      ['shots/a.jpg', photo],
      ['shots/b.jpg', photo],
      ['__MACOSX/shots/._a.jpg', Buffer.alloc(64)],
      ['shots/._b.jpg', Buffer.alloc(64)],
    ]),
  });
  await expect(page.getByText('Image 1 of 2')).toBeVisible();
});

test('a dropped photo is loaded', async ({ page }) => {
  const base64 = (await readFile(fixture('gps.jpg'))).toString('base64');
  const handled = await page.evaluate((data) => {
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], 'dropped.jpg', { type: 'image/jpeg' }));
    return ['dragover', 'drop'].map((type) => {
      const event = new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true });
      document.body.dispatchEvent(event);
      return event.defaultPrevented;
    });
  }, base64);
  expect(handled).toEqual([true, true]);
  await expect(page.getByText('dropped.jpg').first()).toBeVisible();
});

test('replaced previews are released', async ({ page }) => {
  await page.evaluate(() => {
    const counts = { created: new Set<string>(), revoked: new Set<string>() };
    const create = URL.createObjectURL.bind(URL);
    const revoke = URL.revokeObjectURL.bind(URL);
    URL.createObjectURL = (blob) => {
      const url = create(blob);
      counts.created.add(url);
      return url;
    };
    URL.revokeObjectURL = (url) => {
      counts.revoked.add(url);
      revoke(url);
    };
    (window as any).counts = counts;
  });
  for (const name of ['gps.jpg', 'noexif.png', 'exif.png']) {
    await imageInput(page).setInputFiles(fixture(name));
    await expect(page.getByText(name).first()).toBeVisible();
  }
  await expect
    .poll(() =>
      page.evaluate(() => {
        const { created, revoked } = (window as any).counts;
        return [...created].filter((url) => !revoked.has(url)).length;
      }),
    )
    .toBe(1);
});
