import { createRequire } from "node:module";
import { join } from "node:path";
import { homedir } from "node:os";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");

const here = import.meta.dirname;

export default tseslint.config(
  { files: ["src/**/*.ts", "tests/**/*.ts"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ["tests/*.ts", "tests/lib/*.ts"],
          defaultProject: "tsconfig.json",
        },
        tsconfigRootDir: here,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
