import { existsSync, readFileSync, statSync } from "node:fs";
import { registerHooks } from "node:module";
import { dirname, resolve as pathResolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import ts from "typescript";

const REPO_ROOT = pathResolve(dirname(fileURLToPath(import.meta.url)), "../..");

let registered = false;

function resolveTsFile(candidatePath) {
  if (existsSync(candidatePath) && statSync(candidatePath).isFile()) {
    return candidatePath;
  }
  const withExt = `${candidatePath}.ts`;
  if (existsSync(withExt) && statSync(withExt).isFile()) {
    return withExt;
  }
  const indexTs = pathResolve(candidatePath, "index.ts");
  if (existsSync(indexTs) && statSync(indexTs).isFile()) {
    return indexTs;
  }
  return null;
}

function isTsParent(parentURL) {
  if (!parentURL) return false;
  try {
    const parsed = new URL(parentURL);
    return parsed.protocol === "file:" && parsed.pathname.endsWith(".ts");
  } catch {
    return false;
  }
}

function ensureHooksRegistered() {
  if (registered) return;
  registered = true;

  registerHooks({
    resolve(specifier, context, nextResolve) {
      if (isTsParent(context.parentURL)) {
        if (specifier.startsWith("./") || specifier.startsWith("../")) {
          const parentDir = dirname(fileURLToPath(new URL(context.parentURL)));
          const resolved = resolveTsFile(pathResolve(parentDir, specifier));
          if (resolved) {
            return { url: pathToFileURL(resolved).href, shortCircuit: true };
          }
        } else if (specifier.startsWith("$lib/")) {
          const resolved = resolveTsFile(pathResolve(REPO_ROOT, "src/lib", specifier.slice("$lib/".length)));
          if (resolved) {
            return { url: pathToFileURL(resolved).href, shortCircuit: true };
          }
        } else if (specifier.startsWith("$src/")) {
          const resolved = resolveTsFile(pathResolve(REPO_ROOT, "src", specifier.slice("$src/".length)));
          if (resolved) {
            return { url: pathToFileURL(resolved).href, shortCircuit: true };
          }
        }
      }
      return nextResolve(specifier, context);
    },
    load(url, context, nextLoad) {
      const parsed = new URL(url);
      if (parsed.protocol === "file:" && parsed.pathname.endsWith(".ts")) {
        const filePath = fileURLToPath(parsed);
        const source = readFileSync(filePath, "utf8");
        const { outputText } = ts.transpileModule(source, {
          fileName: filePath,
          compilerOptions: {
            module: ts.ModuleKind.ESNext,
            target: ts.ScriptTarget.ES2022,
            verbatimModuleSyntax: true,
          },
        });
        return { format: "module", shortCircuit: true, source: outputText };
      }
      return nextLoad(url, context);
    },
  });
}

export async function loadTs(repoRelativePath) {
  ensureHooksRegistered();
  const targetUrl = new URL(repoRelativePath, pathToFileURL(`${REPO_ROOT}/`)).href;
  return import(targetUrl);
}
