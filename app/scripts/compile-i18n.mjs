import { compile } from "@inlang/paraglide-js";
import { fileURLToPath } from "node:url";

await compile({
  project: fileURLToPath(new URL("../project.inlang", import.meta.url)),
  outdir: fileURLToPath(new URL("../src/lib/paraglide", import.meta.url)),
  strategy: ["localStorage", "preferredLanguage", "baseLocale"],
  // Validate a fresh output tree, even if the SDK only warns about an import error.
  cleanOutdir: true,
});
