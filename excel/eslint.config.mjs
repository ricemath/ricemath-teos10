import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL(".", import.meta.url));
const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`,
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(resolve(root, "tests"), [".ts"])],
  {
    ...parsed.options,
    types: ["node"],
    typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
  },
);

export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
