import { test as componentTest, expect } from '../../vendor/duvay/sdk/testing.js';

/** @import { Locator, PlaywrightTestArgs, PlaywrightTestOptions, PlaywrightWorkerArgs, PlaywrightWorkerOptions, TestType } from '@playwright/test' */
/** @typedef {{ mount: (html: string) => Promise<Locator>, accessibilityErrors: () => Promise<unknown[]> }} ComponentFixtures */

const test = /** @type {TestType<PlaywrightTestArgs & PlaywrightTestOptions & ComponentFixtures, PlaywrightWorkerArgs & PlaywrightWorkerOptions>} */ (componentTest);

const tools = JSON.stringify([
  { id: 'one', name: 'ONE', summary: 'The first tool', href: 'https://one.example' },
  { id: 'two', name: 'TWO', summary: 'The second tool', href: 'https://two.example' },
]);

test('shows a link for each other tool', async ({ mount, page }) => {
  await mount(`<vy-family-strip current="one" tools='${tools}'></vy-family-strip>`);
  await expect(page.getByRole('link', { name: /TWO/ })).toHaveAttribute('href', 'https://two.example');
});

test('marks the current tool and does not link it', async ({ mount, page }) => {
  await mount(`<vy-family-strip current="one" tools='${tools}'></vy-family-strip>`);
  await expect(page.locator('[aria-current="true"]')).toContainText('ONE (this site)');
  await expect(page.getByRole('link', { name: /ONE/ })).toHaveCount(0);
});

test('takes the tools as a property', async ({ mount, page }) => {
  await mount('<vy-family-strip current="two"></vy-family-strip>');
  await page.evaluate((list) => { /** @type {HTMLElement & {tools: unknown}} */ (document.querySelector('vy-family-strip')).tools = JSON.parse(list); }, tools);
  await expect(page.getByRole('link', { name: /ONE/ })).toHaveAttribute('href', 'https://one.example');
});

test('Tab reaches the link', async ({ mount, page }) => {
  await mount(`<vy-family-strip current="one" tools='${tools}'></vy-family-strip>`);
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: /TWO/ })).toBeFocused();
});

test('has no accessibility errors', async ({ mount, accessibilityErrors }) => {
  await mount(`<vy-family-strip current="one" tools='${tools}'></vy-family-strip>`);
  expect(await accessibilityErrors()).toEqual([]);
});
