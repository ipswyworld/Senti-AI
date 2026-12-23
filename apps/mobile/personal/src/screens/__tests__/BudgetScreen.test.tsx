import React from 'react';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import BudgetScreen from '../BudgetScreen';
import { useOfflineSync } from '../../lib/offlineSync';
import { installFakeApi } from '../../../jest/fakeApi';

const summary = {
  month_total_expense_kes: 9000,
  by_category: [{ category: 'transport', total_kes: 4000 }],
};

beforeEach(async () => {
  await AsyncStorage.clear();
  useOfflineSync.setState({ pending: [], failed: [], syncedAt: 0 });
  await AsyncStorage.setItem('senti_access_token', 'tok');
});

async function openModal() {
  fireEvent.press(await screen.findByLabelText('Add expense'));
}

describe('BudgetScreen', () => {
  it('renders real totals and debit transactions only', async () => {
    installFakeApi({
      'GET /api/v2/me/transactions': {
        body: [
          { transaction_id: 'a', amount_kes: 400, direction: 'expense', category: 'transport', description: 'Matatu', occurred_at: new Date().toISOString() },
          { transaction_id: 'b', amount_kes: 9999, direction: 'income', category: 'salary', description: 'Pay', occurred_at: new Date().toISOString() },
        ],
      },
      'GET /api/v2/me/transactions/summary': { body: summary },
    });
    render(<BudgetScreen />);
    expect(await screen.findByText('KES 9,000')).toBeTruthy();
    expect(screen.getByText('Matatu')).toBeTruthy();
    expect(screen.queryByText('Pay')).toBeNull();
  });

  it('POSTs a new expense with the typed fields, then reloads', async () => {
    let created = 0;
    const api = installFakeApi({
      'GET /api/v2/me/transactions': { body: [] },
      'GET /api/v2/me/transactions/summary': { body: summary },
      'POST /api/v2/me/transactions': () => { created += 1; return { body: {} }; },
    });
    render(<BudgetScreen />);
    await openModal();
    fireEvent.changeText(screen.getByPlaceholderText('e.g. Carrefour Westlands'), '  Lunch  ');
    fireEvent.changeText(screen.getByPlaceholderText('e.g. 2500'), '350');
    fireEvent.press(screen.getByText('food'));
    fireEvent.press(screen.getByText('Log Expense'));

    await waitFor(() => expect(created).toBe(1));
    const post = api.calls.find((c) => c.method === 'POST')!;
    expect(post.body).toEqual({
      amount_kes: 350, direction: 'expense', category: 'food', description: 'Lunch',
      occurred_at: expect.any(String), idempotency_key: expect.any(String),
    });
    expect(post.headers['Idempotency-Key']).toBe(post.body.idempotency_key);
    expect(post.headers.Authorization).toBe('Bearer tok');
    await waitFor(() => expect(api.calls.filter((c) => c.method === 'GET').length).toBeGreaterThan(2));
  });

  it('rejects a zero/invalid amount with a visible message and makes no request', async () => {
    const api = installFakeApi({
      'GET /api/v2/me/transactions': { body: [] },
      'GET /api/v2/me/transactions/summary': { body: summary },
    });
    render(<BudgetScreen />);
    await openModal();
    fireEvent.changeText(screen.getByPlaceholderText('e.g. 2500'), '0');
    fireEvent.press(screen.getByText('Log Expense'));
    expect(await screen.findByText('Enter an amount greater than zero')).toBeTruthy();
    expect(api.calls.some((c) => c.method === 'POST')).toBe(false);
  });

  it('tells the user when the server refuses it and keeps their input', async () => {
    installFakeApi({
      'GET /api/v2/me/transactions': { body: [] },
      'GET /api/v2/me/transactions/summary': { body: summary },
      'POST /api/v2/me/transactions': { status: 400, body: { error: { code: 'VALIDATION_ERROR', message: 'Bad amount' } } },
    });
    render(<BudgetScreen />);
    await openModal();
    fireEvent.changeText(screen.getByPlaceholderText('e.g. 2500'), '100');
    fireEvent.press(screen.getByText('Log Expense'));
    expect(await screen.findByText('Could not save: Bad amount')).toBeTruthy();
    expect(screen.getByPlaceholderText('e.g. 2500').props.value).toBe('100');
  });

  it('keeps an expense typed offline and sends the same one when asked again', async () => {
    let online = false;
    const api = installFakeApi({
      'GET /api/v2/me/transactions': { body: [] },
      'GET /api/v2/me/transactions/summary': { body: summary },
      'POST /api/v2/me/transactions': () => { if (!online) throw new TypeError('Network request failed'); return { body: {} }; },
    });
    render(<BudgetScreen />);
    await openModal();
    fireEvent.changeText(screen.getByPlaceholderText('e.g. 2500'), '100');
    fireEvent.press(screen.getByText('Log Expense'));
    expect(await screen.findByText(/Saved on this phone/)).toBeTruthy();
    expect(screen.getByText('Waiting to sync')).toBeTruthy();

    online = true;
    await act(async () => { await useOfflineSync.getState().flush(true); });
    await waitFor(() => expect(screen.queryByText('Waiting to sync')).toBeNull());
    const posts = api.calls.filter((c) => c.method === 'POST');
    expect(posts).toHaveLength(2);
    expect(posts[1].body).toEqual(posts[0].body);
  });
});
