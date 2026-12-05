import React from 'react';
import { fireEvent, render, screen, waitFor } from '@testing-library/react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import AuthScreen from '../AuthScreen';
import { useStore } from '../../store/useStore';
import { installFakeApi } from '../../../jest/fakeApi';
import { getToken } from '../../lib/api';

jest.mock('../../lib/notificationSocket', () => ({ subscribeToNotifications: jest.fn(() => () => undefined) }));

const initial = useStore.getState();

beforeEach(async () => {
  await AsyncStorage.clear();
  useStore.setState({ ...initial, isLoading: false, isAuthenticated: false, authError: null }, true);
});

describe('AuthScreen', () => {
  it('requires a phone number before calling the API', async () => {
    const api = installFakeApi({});
    render(<AuthScreen navigation={{}} />);
    fireEvent.press(screen.getByLabelText('Sign in'));
    expect(await screen.findByText('Enter your phone number')).toBeTruthy();
    expect(api.calls).toHaveLength(0);
  });

  it('signs in with {phone}, stores the token and flips the store to authenticated', async () => {
    const api = installFakeApi({
      'POST /api/v2/auth/login': { body: { token: 'jwt-1', user_hash: 'h', tier: 'personal', expires_in: 3600 } },
      'GET /api/v2/chat/thread': { body: [] },
    });
    render(<AuthScreen navigation={{}} />);
    fireEvent.changeText(screen.getByLabelText('Phone number'), ' 0712345678 ');
    fireEvent.press(screen.getByLabelText('Sign in'));
    await waitFor(() => expect(useStore.getState().isAuthenticated).toBe(true));
    expect(api.calls[0].body).toEqual({ phone: '0712345678' });
    expect(await getToken()).toBe('jwt-1');                               // in the keystore
    expect(await AsyncStorage.getItem('senti_access_token')).toBeNull();   // never in plain storage
  });

  it('shows the server message for a bad login instead of "[object Object]"', async () => {
    installFakeApi({
      'POST /api/v2/auth/login': { status: 401, body: { error: { code: 'UNAUTHORIZED', message: 'No account for that phone' } } },
    });
    render(<AuthScreen navigation={{}} />);
    fireEvent.changeText(screen.getByLabelText('Phone number'), '0700000000');
    fireEvent.press(screen.getByLabelText('Sign in'));
    expect(await screen.findByLabelText('Sign-in error')).toBeTruthy();
    expect(screen.getByText('No account for that phone')).toBeTruthy();
    expect(useStore.getState().isAuthenticated).toBe(false);
  });

  it('register mode posts {phone, name} then signs in', async () => {
    const api = installFakeApi({
      'POST /api/v2/auth/register': { body: { token: 't' } },
      'POST /api/v2/auth/login': { body: { token: 'jwt-2' } },
      'GET /api/v2/chat/thread': { body: [] },
    });
    render(<AuthScreen navigation={{}} />);
    fireEvent.press(screen.getByLabelText('Switch to register'));
    fireEvent.changeText(screen.getByLabelText('Full name'), ' Amina ');
    fireEvent.changeText(screen.getByLabelText('Phone number'), '0799999999');
    fireEvent.press(screen.getByLabelText('Create account'));
    await waitFor(() => expect(useStore.getState().isAuthenticated).toBe(true));
    expect(api.calls[0]).toMatchObject({ path: '/api/v2/auth/register', body: { phone: '0799999999', name: 'Amina' } });
    expect(api.calls[1].path).toBe('/api/v2/auth/login');
  });
});
