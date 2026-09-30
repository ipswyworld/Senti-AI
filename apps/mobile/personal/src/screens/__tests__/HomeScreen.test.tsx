import React from 'react';
import { render, screen, waitFor } from '@testing-library/react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import HomeScreen from '../HomeScreen';
import { installFakeApi } from '../../../jest/fakeApi';

jest.mock('../../lib/notificationSocket', () => ({
  subscribeToNotifications: jest.fn(() => () => undefined),
}));

const nav = { navigate: jest.fn() };

const txn = (over: any = {}) => ({
  transaction_id: 't1',
  amount_kes: 1500,
  direction: 'expense',
  category: 'food',
  description: 'Naivas',
  occurred_at: new Date().toISOString(),
  ...over,
});

beforeEach(async () => {
  await AsyncStorage.clear();
  await AsyncStorage.setItem('senti_access_token', 'tok');
});

describe('HomeScreen', () => {
  it('renders income, expenses, net and recent transactions from the API, sending the bearer token', async () => {
    const api = installFakeApi({
      'GET /api/v2/auth/me': { body: { name_display: 'Wanjiru Kamau' } },
      'GET /api/v2/me/transactions/summary': {
        body: {
          month_total_income_kes: 50000,
          month_total_expense_kes: 12000,
          by_category: [{ category: 'food', total_kes: 7000 }],
        },
      },
      'GET /api/v2/me/transactions': { body: [txn(), txn({ transaction_id: 't2', description: 'Salary', direction: 'income', amount_kes: 50000 })] },
    });

    render(<HomeScreen navigation={nav} />);

    expect(await screen.findByText('+KES 38,000')).toBeTruthy();
    expect(screen.getByText('↑ KES 50,000')).toBeTruthy();
    expect(screen.getByText('↓ KES 12,000')).toBeTruthy();
    expect(screen.getByText('Naivas')).toBeTruthy();
    expect(screen.getByText('Salary')).toBeTruthy();
    expect(screen.getByText('Wanjiru 👋')).toBeTruthy();
    expect(screen.getByText('KES 7,000')).toBeTruthy();
    expect(api.calls.every((c) => c.headers.Authorization === 'Bearer tok')).toBe(true);
  });

  it('shows a NEGATIVE net with its sign when spending exceeds income (regression)', async () => {
    installFakeApi({
      'GET /api/v2/auth/me': { body: { name_display: null } },
      'GET /api/v2/me/transactions/summary': {
        body: { month_total_income_kes: 1000, month_total_expense_kes: 1500, by_category: [] },
      },
      'GET /api/v2/me/transactions': { body: [] },
    });
    render(<HomeScreen navigation={nav} />);
    expect(await screen.findByText('-KES 500')).toBeTruthy();
    expect(screen.queryByText('+KES 500')).toBeNull();
  });

  it('shows an honest empty state and zeroes when the API has nothing or fails', async () => {
    installFakeApi({
      'GET /api/v2/auth/me': 500,
      'GET /api/v2/me/transactions/summary': 500,
      'GET /api/v2/me/transactions': 500,
    });
    render(<HomeScreen navigation={nav} />);
    await waitFor(() => expect(screen.getByText('No transactions logged yet')).toBeTruthy());
    expect(screen.getByText('there 👋')).toBeTruthy();
    expect(screen.queryByText(/NaN/)).toBeNull();
  });
});
