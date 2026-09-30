import React from 'react';
import { fireEvent, render, screen, waitFor } from '@testing-library/react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import ChatScreen from '../ChatScreen';
import { useStore } from '../../store/useStore';
import { installFakeApi } from '../../../jest/fakeApi';

const mockSubscribeToThread = jest.fn((_id: string, _cb: any) => () => undefined);
jest.mock('../../lib/threadSocket', () => ({
  subscribeToThread: (id: string, cb: any) => mockSubscribeToThread(id, cb),
}));

const initial = useStore.getState();

beforeEach(async () => {
  mockSubscribeToThread.mockClear();
  await AsyncStorage.clear();
  await AsyncStorage.setItem('senti_access_token', 'tok');
  useStore.setState({ ...initial, chatMessages: [], activeThreadId: null, threads: [], chatLoading: false }, true);
});

describe('ChatScreen', () => {
  it('shows the empty prompt when there are no messages', () => {
    render(<ChatScreen />);
    expect(screen.getByText(/Ask Senti about your budget/)).toBeTruthy();
  });

  it('sends {content, thread_id:null}, shows the assistant reply, and adopts the new thread', async () => {
    const api = installFakeApi({
      'POST /api/v2/chat/message': {
        body: { message_id: 'm2', thread_id: 'th-1', response: 'PAYE on 100k is about X', fee_used: false, response_type: 'answer', latency_ms: 5, trust_assessment: null },
      },
      'GET /api/v2/chat/thread': { body: [] },
    });
    render(<ChatScreen />);
    fireEvent.changeText(screen.getByLabelText('Chat input field'), '  What is my PAYE?  ');
    fireEvent.press(screen.getByLabelText(/send/i));

    expect(await screen.findByText('PAYE on 100k is about X')).toBeTruthy();
    expect(screen.getByText('What is my PAYE?')).toBeTruthy();
    expect(api.calls[0].body).toEqual({ content: 'What is my PAYE?', thread_id: null });
    expect(api.calls[0].headers.Authorization).toBe('Bearer tok');
    await waitFor(() => expect(useStore.getState().activeThreadId).toBe('th-1'));
  });

  it('never sends an empty/whitespace message', async () => {
    const api = installFakeApi({});
    render(<ChatScreen />);
    fireEvent.changeText(screen.getByLabelText('Chat input field'), '   ');
    fireEvent.press(screen.getByLabelText(/send/i));
    await new Promise((r) => setTimeout(r, 0));
    expect(api.calls).toHaveLength(0);
  });

  it('surfaces a failed send honestly, with the server reason, not a fabricated reply', async () => {
    installFakeApi({
      'POST /api/v2/chat/message': { status: 429, body: { error: { code: 'RATE_LIMITED', message: 'Slow down' } } },
    });
    render(<ChatScreen />);
    fireEvent.changeText(screen.getByLabelText('Chat input field'), 'hello');
    fireEvent.press(screen.getByLabelText(/send/i));
    expect(await screen.findByText("Couldn't send that (Slow down). Please try again.")).toBeTruthy();
  });

  it('subscribes to the active thread and appends live messages without duplicating', async () => {
    useStore.setState({ activeThreadId: 'th-9', chatMessages: [] });
    render(<ChatScreen />);
    expect(mockSubscribeToThread).toHaveBeenCalledWith('th-9', expect.any(Function));
    const cb = mockSubscribeToThread.mock.calls[0][1];
    cb({ message_id: 'live-1', role: 'assistant', content: 'from another device' });
    expect(await screen.findByText('from another device')).toBeTruthy();
    cb({ message_id: 'live-1', role: 'assistant', content: 'from another device' });
    expect(screen.getAllByText('from another device')).toHaveLength(1);
  });
});
