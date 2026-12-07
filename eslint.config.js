import js from "@eslint/js";
import globals from "globals";
import react from "eslint-plugin-react";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

export default tseslint.config(
  // Vite rewrites its config to a timestamped sibling on reload; it's gitignored
  // build machinery, not source.
  {
    ignores: [
      "**/dist",
      "**/target",
      "vite.config.ts.timestamp-*.mjs",
      // Separate deployable with its own tsconfig, lint rules and generated types — the
      // desktop app's browser-oriented config only produces noise against Workers code.
      "control-plane",
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    // Standalone Node maintenance scripts run outside the browser bundle.
    files: ["scripts/**/*.{js,mjs}", "public-overlay/scripts/**/*.{js,mjs}", "packages/mxb-game/bin/**/*.mjs", "packages/mxb-game/samples/node/**/*.mjs", "packages/mxb-mcp/bin/**/*.mjs", "packages/mxb-extensions/src/**/*.mjs"],
    languageOptions: { globals: globals.node },
  },
  {
    // Extension views run in a sandboxed browser frame with `window.mxb` as their whole API.
    files: ["extensions/**/*.{js,mjs}"],
    // Classic scripts: a helper file's top-level functions are used by the page that loads it.
    languageOptions: { sourceType: "script", globals: { ...globals.browser, mxb: "readonly" } },
    rules: { "@typescript-eslint/no-unused-vars": ["error", { vars: "local" }] },
  },
  {
    files: ["**/*.{ts,tsx}"],
    languageOptions: {
      ecmaVersion: 2020,
      globals: globals.browser,
    },
    plugins: { react, "react-hooks": reactHooks },
    rules: {
      ...react.configs.flat.recommended.rules,
      // The two classic hook rules only. v7's `recommended` also enables the React
      // Compiler ruleset (set-state-in-effect, immutability, …), which flags ~50
      // pre-existing patterns across the app — worth its own pass, not a lint-config fix.
      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
      "react/react-in-jsx-scope": "off",
      "react/prop-types": "off",
    },
    settings: { react: { version: "detect" } },
  },
  {
    // react-three-fiber renders three.js objects as JSX (`<mesh castShadow>`,
    // `<ambientLight intensity>`), which eslint-plugin-react judges against the DOM and
    // flags wholesale. @react-three/fiber ships types for them, so tsc is the real check.
    files: [
      "packages/shared/src/Components/Viewer/ModelViewer.tsx",
      "packages/shared/src/Components/Viewer/PoseHandles.tsx",
      "packages/shared/src/Components/Viewer/TrackViewer.tsx",
      "apps/converter/src/Gfx/GfxMarkers.tsx",
      "apps/converter/src/Gfx/GfxHands.tsx",
      "apps/converter/src/Gfx/Glove.tsx",
    ],
    rules: { "react/no-unknown-property": "off" },
  },
);
