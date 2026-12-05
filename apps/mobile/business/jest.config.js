// Jest config for the bare React Native (non-Expo) business app.
// Dependencies are hoisted to the repo root (npm workspaces).
module.exports = {
  preset: 'react-native',
  testEnvironment: 'node',
  testMatch: ['**/*.test.(ts|tsx|js)'],
  setupFiles: ['<rootDir>/jest/setup.js'],
  setupFilesAfterEnv: ['<rootDir>/jest/afterEnv.js'],
  transformIgnorePatterns: [
    'node_modules/(?!((jest-)?react-native|@react-native(-community)?|@react-navigation|react-native-.*|@react-native-async-storage)/)',
  ],
  clearMocks: true,
  testTimeout: 60000,
};
