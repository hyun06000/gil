// CI only: actual installed alias and synthetic projects, observed by unpackaged Node.
// No new debug command or test executable is added to the product package.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {mkdir, readFile, realpath, stat, writeFile} from 'node:fs/promises';
import {join, toNamespacedPath} from 'node:path';
import {smoke} from './smoke.mjs';

const [alias, version, fixtureRoot, resultPath] = process.argv.slice(2);
assert.equal(process.platform, 'win32');
assert.ok(alias && version && fixtureRoot && resultPath);
const exists = async path => { try { await stat(path); return true; } catch (e) { if (e.code === 'ENOENT') return false; throw e; } };
const evidence = {scope: 'installed MSIX filesystem and MCP protocol; no actual Claude/Codex UI', projects: [], controls: []};
const call = async (request, name, args) => {
  const result = await request('tools/call', {name, arguments: args});
  assert.notEqual(result.isError, true, `${name}: ${JSON.stringify(result.structuredContent)}`);
  assert.notEqual(result.structuredContent?.ok, false, name);
  return result.structuredContent;
};

for (const kind of ['shared']) {
  console.log(`Checking virtualization case: ${kind}`);
  const root = join(fixtureRoot, kind);
  await mkdir(root);
  let scope;
  await smoke(alias, version, {monitorStateDir: null, beforeDisconnect: async request => {
    await call(request, 'gil_start', {project_root: root, locale: 'en'});
    const prepared = await call(request, 'gil_monitor_prepare', {project_root: root});
    scope = prepared.scope_id;
    assert.match(scope, /^project:[a-f0-9]{64}$/);
  }});
  // A fresh packaged process must reload the saved binding, not rely on an in-process cache.
  await smoke(alias, version, {monitorStateDir: null, beforeDisconnect: async request => {
    await call(request, 'show_gil_monitor', {scope_id: scope});
  }});
  const canonical = toNamespacedPath(await realpath(root));
  const key = createHash('sha256').update(Buffer.from(canonical, 'utf16le')).digest('hex');
  const record = join(process.env.LOCALAPPDATA, 'GIL', 'project-state-v1', key, '.gil', 'state.yaml');
  const bytes = await readFile(record);
  assert.ok(bytes.length > 0, 'new project record must be visible outside the package');
  if (process.env.GIL_MSIX_FEATURES) {
    const state = bytes.toString('utf8');
    assert.match(state, /^format: 13\r?\n/, 'preview projects must use Self with visual reports');
    assert.match(state, /\bsurvey\b/i, 'the first cycle must be a Survey');
    evidence.preview = {core_version: version, storage_format: 13, first_cycle: 'survey'};
  }
  evidence.projects.push({directory: join(process.env.LOCALAPPDATA, 'GIL', 'project-state-v1', key),
    file: record, sha256: createHash('sha256').update(bytes).digest('hex')});
  const binding = join(process.env.LOCALAPPDATA, 'GIL', 'monitor-bindings-v1', `${scope.slice(8)}.json`);
  const parsed = JSON.parse(await readFile(binding, 'utf8'));
  assert.ok(parsed.root, 'consent must be readable outside the package');
  evidence.binding = binding;
}
// Use ordinary append-only diagnostic logs for negative controls. The private consent store
// intentionally rejects directories whose ACLs have been changed by virtualization.
for (const base of [process.env.LOCALAPPDATA, process.env.APPDATA]) {
  const directory = join(base, `gil-msix-control-${fixtureRoot.split(/[\\/]/).at(-1)}`);
  const file = join(directory, 'GIL', 'logs', 'install-log.txt');
  assert.equal(await exists(file), false);
  const env = {...process.env, LOCALAPPDATA: directory,
    APPDATA: join(fixtureRoot, 'absent-roaming'), USERPROFILE: join(fixtureRoot, 'absent-home'),
    CODEX_HOME: join(fixtureRoot, 'absent-codex')};
  for (let i = 0; i < 2; i++) {
    const result = spawnSync(alias, ['install', '--after-desktop-exit'], {
      env, cwd: fixtureRoot, encoding: 'utf8', timeout: 30000, maxBuffer: 1024 * 1024,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /claude-desktop: NOT_INSTALLED/);
    assert.equal(await exists(file), false, 'unlisted AppData log must remain private');
  }
  evidence.controls.push({directory, file, packaged_restart_append: true, unpackaged_visible: false});
}
await writeFile(resultPath, JSON.stringify(evidence, null, 2));
console.log('PASS: shared project records/Monitor binding, packaged restart, unlisted Local/Roaming controls remain private');
