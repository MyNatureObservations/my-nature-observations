import { readFile } from "node:fs/promises";

async function validateTranslations() {
  const catalogs = {};
  for (const locale of ["en", "sv"]) {
    const { $schema, ...messages } = JSON.parse(
      await readFile(new URL(`../messages/${locale}.json`, import.meta.url), "utf8"),
    );
    catalogs[locale] = messages;
  }

  const keys = new Set([...Object.keys(catalogs.en), ...Object.keys(catalogs.sv)]);
  const errors = [];
  for (const [locale, messages] of Object.entries(catalogs)) {
    const missing = [...keys].filter((key) => !Object.hasOwn(messages, key));
    if (missing.length) errors.push(`Missing message keys in ${locale}: ${missing.join(", ")}`);
  }
  if (errors.length) throw new Error(errors.join("\n"));

  const generated = await import("../src/lib/paraglide/messages.js");
  const missing = [...keys].filter((key) => typeof generated[key] !== "function");
  if (missing.length) {
    const summary = missing.slice(0, 10).join(", ");
    throw new Error(`Missing generated translation functions (${missing.length}): ${summary}${missing.length > 10 ? ", …" : ""}`);
  }

  for (const [locale, messages] of Object.entries(catalogs)) {
    const expected = messages.database_checking;
    if (typeof expected !== "string" || generated.database_checking({}, { locale }) !== expected) {
      throw new Error(`Generated database_checking does not match messages/${locale}.json`);
    }
    console.log(`database_checking [${locale}]: ${expected}`);
  }
  console.log(`Validated ${keys.size} translation functions for en and sv.`);
}

try {
  await validateTranslations();
} catch (error) {
  console.error(`i18n validation failed: ${error.message}`);
  process.exitCode = 1;
}
