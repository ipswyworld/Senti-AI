// apps/web/personal/src/lib/queryClient.js
//
// Mirrors senti_control_centre/src/lib/queryClient.ts's config so both
// apps share the same caching/retry behavior.

import { QueryClient } from '@tanstack/react-query';

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime:   30_000,    // 30 seconds
      retry:       2,
      refetchOnWindowFocus: false,
    },
    mutations: {
      retry: 0,
    },
  },
});
