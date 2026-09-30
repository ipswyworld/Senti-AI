// Native-module mocks shared by every test. Network (fetch) is never
// mocked globally: each test injects its own so an un-mocked request
// fails loudly instead of silently reaching a real server.
jest.mock('@react-native-async-storage/async-storage', () =>
  require('@react-native-async-storage/async-storage/jest/async-storage-mock'),
);
jest.mock('@react-native-community/netinfo', () =>
  require('@react-native-community/netinfo/jest/netinfo-mock.js'),
);
jest.mock('react-native-vector-icons/Ionicons', () => {
  const { Text } = require('react-native');
  return { __esModule: true, default: (props) => require('react').createElement(Text, null, props.name) };
});
