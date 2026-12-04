import { createRequire } from "node:module";
import { join } from "node:path";
import { homedir } from "node:os";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");

const here = import.meta.dirname;
const ts = require("typescript");
const config = ts.readConfigFile(join(here, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(
  { ...config.config, include: ["src/**/*.ts", "tests/**/*.ts", "../wasm/js/quad.d.ts"] },
  ts.sys,
  here,
  { types: ["node"], typeRoots: [join(tools, "node_modules/@types")] },
);
const program = ts.createProgram(parsed.fileNames, parsed.options);

export default tseslint.config(
  { basePath: here, files: ["src/**/*.ts", "tests/**/*.ts"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    basePath: here,
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        programs: [program],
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
