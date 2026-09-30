import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import { webTestConfig } from '../apps/web/test-utils/vitest.shared.js';

// Test config lives beside (not inside) vite.config.js so `vite build` is untouched.
export default webTestConfig(fileURLToPath(new URL('.', import.meta.url)), { plugins: [react()] });
