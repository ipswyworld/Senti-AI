// Shared Vitest configuration for the Senti web apps and senti_control_centre.
//
// Why the React aliasing: the npm workspace hoists one copy of `react` (18.2.0,
// pinned by the React Native apps) to the repository root, while every web app
// resolves its own react@18.3.1 from its local node_modules. A hoisted
// library (react-query, react-router, zustand, ...) that Node loads natively would
// therefore call hooks on a *different* React than the one react-dom renders
// with ("Cannot read properties of null (reading 'useEffect')").
// So we (1) alias react / react-dom to the app-local copy and (2) make Vitest
// process those libraries through Vite (`server.deps.inline`) so the alias applies.
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

const SETUP_FILE = fileURLToPath(new URL('./setup.js', import.meta.url));
const SES_SHIM = fileURLToPath(new URL('./use-sync-external-store-shim.js', import.meta.url));

// Everything that USES REACT HOOKS and is hoisted above the app directory. Icon packages
// (lucide-react, @tabler/icons-react) are deliberately NOT here: they only use forwardRef /
// createElement, which are safe across React copies, and inlining them makes Vite transform
// thousands of icon modules (minutes per run).
const REACT_CONSUMERS = [
  /@tanstack\//,
  /@remix-run\//,
  /react-router/,
  /zustand/,
  /recharts/,
  /react-smooth/,
  /react-transition-group/,
  /react-is/,
  /use-sync-external-store/,
  /@testing-library\//,
  /@simplewebauthn\//,
];

export function webTestConfig(appDir, { plugins = [], test = {} } = {}) {
  const req = createRequire(path.join(appDir, 'package.json'));
  const reactDir = path.dirname(req.resolve('react/package.json'));
  const reactDomDir = path.dirname(req.resolve('react-dom/package.json'));

  return defineConfig({
    plugins,
    resolve: {
      alias: [
        { find: /^react$/, replacement: reactDir },
        { find: /^react\/(.*)$/, replacement: `${reactDir}/$1` },
        { find: /^react-dom$/, replacement: reactDomDir },
        { find: /^react-dom\/(.*)$/, replacement: `${reactDomDir}/$1` },
        // zustand -> use-sync-external-store (CommonJS) would pull the hoisted react.
        { find: /^use-sync-external-store\/(shim(\/with-selector)?|with-selector)(\.js)?$/, replacement: SES_SHIM },
      ],
      dedupe: ['react', 'react-dom'],
      // Prefer ESM builds so inlined libraries import react through Vite (aliased), not a native require().
      mainFields: ['module', 'jsnext:main', 'jsnext', 'main'],
    },
    test: {
      environment: 'jsdom',
      globals: true,
      css: false,
      // Generous: first-render imports are slow on busy CI runners and dev laptops.
      testTimeout: 30000,
      hookTimeout: 60000,
      setupFiles: [SETUP_FILE],
      include: ['src/**/*.test.{js,jsx,ts,tsx}'],
      server: { deps: { inline: REACT_CONSUMERS } },
      ...test,
    },
  });
}
