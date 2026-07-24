const path = require('path');
const {getDefaultConfig, mergeConfig} = require('@react-native/metro-config');

// Real fix (verified live via `npx react-native bundle`, not assumed):
// a plain getDefaultConfig() bundle failed with "Unable to resolve
// module @babel/runtime/..." even though @babel/runtime is a real,
// installed dependency at the repo root. Metro's default resolver only
// walks node_modules starting from `projectRoot` (this app's own
// folder) and doesn't do a plain Node-style upward directory walk the
// way `require()` does, so in an npm workspaces monorepo (node_modules
// hoisted to the repo root) it never finds the hoisted root packages
// unless explicitly told to. This is the standard, documented
// Metro+monorepo fix: watch the repo root so Haste/Metro's file
// watcher can see hoisted packages, and add the root node_modules to
// nodeModulesPaths so resolution actually checks it. Same fix applied
// to apps/mobile/business - mirrored exactly, not reinvented.
const workspaceRoot = path.resolve(__dirname, '../../..');
const projectRoot = __dirname;

const config = {
  watchFolders: [workspaceRoot],
  resolver: {
    nodeModulesPaths: [
      path.resolve(projectRoot, 'node_modules'),
      path.resolve(workspaceRoot, 'node_modules'),
    ],
  },
};

module.exports = mergeConfig(getDefaultConfig(__dirname), config);
