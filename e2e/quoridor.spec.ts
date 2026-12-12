import { expect, type Page, test } from '@playwright/test';

function cell(page: Page, row: number, col: number) {
  return page.getByRole('button', { name: new RegExp(`^Row ${row}, column ${col}(?::|$)`) });
}

async function openHumanGame(page: Page) {
  await page.goto('/bodoge/quoridor');
  await page.getByRole('combobox', { name: 'Player 2 controller' }).selectOption('human');
  await expect(page.getByRole('status')).toHaveText('Player 1’s turn');
}

test('opens Quoridor from home and plays against the CPU by default', async ({ page }) => {
  await page.goto('/bodoge/');
  await page.getByRole('link', { name: /Quoridor Race/ }).click();
  await expect(page).toHaveURL(/\/quoridor$/);
  await expect(page.getByRole('heading', { name: 'Quoridor' })).toBeVisible();
  await expect(page.getByRole('combobox', { name: 'Player 2 controller' })).toHaveValue('cpu');
  await expect(cell(page, 7, 5)).toBeDisabled();
  await cell(page, 8, 5).click();
  await expect(cell(page, 8, 5)).toHaveAccessibleName('Row 8, column 5: Player 1 pawn');
  await expect(page.getByRole('status')).toHaveText('Player 1’s turn');
  await expect(page.getByRole('button', { name: 'Horizontal wall', exact: true })).toBeEnabled();

  await page.getByRole('region', { name: 'Quoridor board' }).locator('.quoridor-cell:enabled').first().click();
  await page.getByRole('button', { name: 'New game' }).click();
  await expect(cell(page, 9, 5)).toHaveAccessibleName('Row 9, column 5: Player 1 pawn');
  await expect(cell(page, 1, 5)).toHaveAccessibleName('Row 1, column 5: Player 2 pawn');
  await expect(page.getByRole('status')).toHaveText('Player 1’s turn');
});

test('places a wall, rejects crossings and blocks pawn movement', async ({ page }) => {
  await openHumanGame(page);
  await page.getByRole('button', { name: 'Horizontal wall', exact: true }).click();
  await page.getByRole('button', { name: 'Place horizontal wall at row 7, column 4', exact: true }).click();
  await expect(page.getByRole('img', { name: 'Placed horizontal wall at row 7, column 4' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Player 1', exact: true })).toContainText('9 walls left');
  await expect(page.getByRole('status')).toHaveText('Player 2’s turn');

  await page.getByRole('button', { name: 'Vertical wall', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Place vertical wall at row 7, column 4', exact: true })).toHaveCount(
    0,
  );
  await expect(page.getByRole('button', { name: 'Place vertical wall at row 7, column 5', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Move pawn' }).click();
  await cell(page, 2, 5).click();
  await cell(page, 8, 5).click();
  await cell(page, 3, 5).click();
  await expect(cell(page, 7, 5)).toBeDisabled();
  await expect(cell(page, 8, 6)).toBeEnabled();
});

test('jumps a pawn and ends the game when a player reaches the opposite edge', async ({ page }) => {
  await openHumanGame(page);
  for (const row of [8, 2, 7, 3, 6, 4, 5]) await cell(page, row, 5).click();
  await expect(cell(page, 5, 5)).toBeDisabled();
  await expect(cell(page, 6, 5)).toBeEnabled();
  for (const row of [6, 4, 7, 3, 8, 2, 9]) await cell(page, row, 5).click();
  await expect(page.getByRole('status')).toHaveText('Player 2 wins!');
  await expect(cell(page, 1, 5)).toBeDisabled();
  await expect(page.getByRole('button', { name: 'Horizontal wall', exact: true })).toBeDisabled();
});
