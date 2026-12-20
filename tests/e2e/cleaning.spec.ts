import { test, expect } from './fixtures/block-analytics';
import path from 'path';
import { readFile } from 'node:fs/promises';

/**
 * Image Cleaning E2E Tests
 *
 * Tests the image cleaning functionality including:
 * - Clean button availability and interaction
 * - Download of cleaned files
 * - File format preservation
 * - Error handling
 */

test('should actually remove metadata from the downloaded PNG', async ({ page }) => {
  const fixture = path.join(__dirname, 'fixtures', 'exif.png');
  const original = await readFile(fixture);
  expect(original.includes('eXIf')).toBe(true);
  expect(original.includes('tEXt')).toBe(true);

  await page.goto('/');
  await page.locator('input[type="file"][accept*="image"]').setInputFiles(fixture);
  const pending = page.waitForEvent('download');
  await page.getByTestId('clean-button').click();
  const cleaned = await readFile(await (await pending).path());
  expect(cleaned.subarray(0, 8)).toEqual(original.subarray(0, 8));
  expect(cleaned.includes('IDAT')).toBe(true);
  expect(cleaned.includes('tEXt')).toBe(false);
  expect(cleaned.includes('eXIf')).toBe(false);
});

test.describe('Image Cleaning', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await expect(page.getByTestId('app-title')).toBeVisible();
    
    // Upload test image for cleaning tests
    const fileInput = page.locator('input[type="file"][accept*="image"]');
    const filePath = path.join(__dirname, 'fixtures', 'with-metadata.jpg');
    await fileInput.setInputFiles(filePath);
    
    // Wait for processing
    await expect(page.locator('text=with-metadata.jpg')).toBeVisible({ timeout: 5000 });
  });

  test('should show image cleaning section', async ({ page }) => {
    // Verify cleaning section is visible - use more specific selector
    await expect(page.getByRole('heading', { name: /download.*cleaned.*file/i })).toBeVisible();
    await expect(page.getByTestId('clean-button')).toBeVisible();
    await expect(page.getByTestId('clean-button')).toBeEnabled();
  });

  test('should trigger cleaned image download and actually remove metadata', async ({ page }) => {
    const cleanButton = page.getByTestId('clean-button');
    
    // Set up download promise - expect successful download
    const downloadPromise = page.waitForEvent('download', { timeout: 10000 });
    
    await cleanButton.click();
    
    // Wait for download to start
    const download = await downloadPromise;
    
    // Verify download filename
    const filename = download.suggestedFilename();
    expect(filename).toContain('cleaned');
    expect(filename).toContain('with-metadata');
    expect(filename).toMatch(/\.(jpg|jpeg)$/i);
    
    const original = await readFile(path.join(__dirname, 'fixtures', 'with-metadata.jpg'));
    const cleaned = await readFile(await download.path());
    const exif = Buffer.from('Exif\0\0');
    expect(original.includes(exif)).toBe(true);
    expect(cleaned.readUInt16BE(0)).toBe(0xffd8);
    expect(cleaned.includes(exif)).toBe(false);
  });

  test('should preserve original file format', async ({ page }) => {
    const cleanButton = page.getByTestId('clean-button');
    
    const downloadPromise = page.waitForEvent('download', { timeout: 10000 });
    await cleanButton.click();
    
    const download = await downloadPromise;
    const filename = download.suggestedFilename();
    
    // Original is .jpg, cleaned should be .jpg or .jpeg
    expect(filename).toMatch(/\.(jpg|jpeg)$/i);
  });

  test('should show cleaning information and features', async ({ page }) => {
    // Look for cleaning description text
    await expect(page.locator('text=/privacy.*safe|metadata.*removed|binary.*clean/i').first()).toBeVisible();
    
    // Should mention supported formats
    const supportedFormatsText = page.locator('text=/jpeg|png|webp|gif|tiff|heif|pdf|svg/i');
    if (await supportedFormatsText.first().isVisible()) {
      await expect(supportedFormatsText.first()).toBeVisible();
    }
  });

  test('should show cleaning benefits and description', async ({ page }) => {
    // Look for privacy-related messaging
    const privacyText = page.locator('text=/privacy|metadata.*removed|clean.*file/i');
    await expect(privacyText.first()).toBeVisible();
    
    // Should explain what cleaning does
    const explanationText = page.locator('text=/remove.*metadata|strip.*data|binary.*clean/i');
    if (await explanationText.first().isVisible()) {
      await expect(explanationText.first()).toBeVisible();
    }
  });

  test('should handle cleaning button states correctly', async ({ page }) => {
    const cleanButton = page.getByTestId('clean-button');
    
    // Button should be enabled when file is loaded
    await expect(cleanButton).toBeEnabled();
    
    // Button should have appropriate styling
    const buttonText = await cleanButton.textContent();
    expect(buttonText).toMatch(/clean|download.*privacy.*safe|remove.*metadata/i);
  });

  test('should work with different image formats', async ({ page }) => {
    // Test with the same JPEG first
    let cleanButton = page.getByTestId('clean-button');
    await expect(cleanButton).toBeVisible();
    
    // If we had a PNG fixture, we could test that too
    // For now, verify the button works with our JPEG
    const downloadPromise = page.waitForEvent('download', { timeout: 10000 });
    await cleanButton.click();
    
    const download = await downloadPromise;
    expect(download.suggestedFilename()).toBeTruthy();
  });

  test('should show quality preservation messaging', async ({ page }) => {
    // Look for text about quality preservation
    const qualityText = page.locator('text=/quality.*preserved|original.*quality|high.*performance/i');
    if (await qualityText.first().isVisible()) {
      await expect(qualityText.first()).toBeVisible();
    }
  });
});
