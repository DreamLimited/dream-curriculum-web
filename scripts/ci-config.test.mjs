// Regression guard for .gitlab-ci.yml (DreamLimited/dream-curriculum-web#2).
// The build job must run on the default branch, so that merges to main
// produce a default-branch pipeline that proves docs:build still compiles.
// Run with: node --test scripts/ci-config.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const ci = readFileSync(join(root, ".gitlab-ci.yml"), "utf8");

// Text of one top-level job block: from "<name>:" at column 0 to the next top-level key.
function jobBlock(name) {
  const lines = ci.split("\n");
  const start = lines.findIndex((l) => l === `${name}:`);
  assert.notEqual(start, -1, `job "${name}" must exist in .gitlab-ci.yml`);
  const out = [];
  for (let i = start + 1; i < lines.length; i++) {
    if (/^\S/.test(lines[i]) && !lines[i].startsWith("#")) break;
    out.push(lines[i]);
  }
  return out.join("\n");
}

test("build job runs on the default branch", () => {
  const block = jobBlock("build");
  assert.match(block, /\$CI_COMMIT_BRANCH == \$CI_DEFAULT_BRANCH/);
  assert.match(block, /when: always/);
});

test("build job still runs on merge request pipelines", () => {
  assert.match(jobBlock("build"), /\$CI_PIPELINE_SOURCE == "merge_request_event"/);
});

test("build job proves the docs site compiles", () => {
  assert.match(jobBlock("build"), /npm run docs:build/);
});

test("build stage is declared", () => {
  assert.match(ci, /stages:\n(\s+-\s+\S+\n)*\s+-\s+build\n/);
});
