// Runs after the test framework is installed: reset the in-memory keystore mock between tests.
beforeEach(() => {
  require('react-native-keychain').__store.clear();
});
