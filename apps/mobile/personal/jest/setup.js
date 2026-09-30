// Native-module mocks shared by every test. Network (fetch) is never
// mocked globally: each test injects its own so an un-mocked request
// fails loudly instead of silently reaching a real server.
jest.mock('@react-native-async-storage/async-storage', () =>
  require('@react-native-async-storage/async-storage/jest/async-storage-mock'),
);
jest.mock('@react-native-community/netinfo', () =>
  require('@react-native-community/netinfo/jest/netinfo-mock.js'),
);
jest.mock('react-native-config', () => ({
  __esModule: true,
  default: { API_BASE_URL: 'http://api.test' },
}));
jest.mock('react-native-linear-gradient', () => {
  const { View } = require('react-native');
  return { __esModule: true, default: View };
});
jest.mock('react-native-biometrics', () => {
  const instance = {
    isSensorAvailable: jest.fn().mockResolvedValue({ available: false, biometryType: undefined }),
    biometricKeysExist: jest.fn().mockResolvedValue({ keysExist: false }),
    createKeys: jest.fn().mockResolvedValue({ publicKey: 'pk' }),
    createSignature: jest.fn().mockResolvedValue({ success: true, signature: 'sig' }),
    deleteKeys: jest.fn().mockResolvedValue({ keysDeleted: true }),
  };
  return {
    __esModule: true,
    default: jest.fn(() => instance),
    BiometryTypes: { TouchID: 'TouchID', FaceID: 'FaceID', Biometrics: 'Biometrics' },
    __instance: instance,
  };
});
