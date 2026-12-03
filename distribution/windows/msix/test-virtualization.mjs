// CI only: actual installed alias and synthetic projects, observed by unpackaged Node.
// No new debug command or test executable is added to the product package.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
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

for (const kind of ['shared', 'local-control', 'roaming-control']) {
  console.log(`Checking virtualization case: ${kind}`);
  const root = join(fixtureRoot, kind);
  await mkdir(root);
  const control = kind === 'shared' ? null : kind === 'local-control'
    ? join(process.env.LOCALAPPDATA, 'GIL', `msix-control-${fixtureRoot.split(/[\\/]/).at(-1)}`)
    : join(process.env.APPDATA, `gil-msix-control-${fixtureRoot.split(/[\\/]/).at(-1)}`);
  if (control) assert.equal(await exists(control), false, 'negative control must start absent');
  let scope;
  await smoke(alias, version, {monitorStateDir: control, beforeDisconnect: async request => {
    await call(request, 'gil_start', {project_root: root, locale: 'en'});
    const prepared = await call(request, 'gil_monitor_prepare', {project_root: root});
    scope = prepared.scope_id;
    assert.match(scope, /^project:[a-f0-9]{64}$/);
  }});
  // A fresh packaged process must reload the saved binding, not rely on an in-process cache.
  await smoke(alias, version, {monitorStateDir: control, beforeDisconnect: async request => {
    await call(request, 'show_gil_monitor', {scope_id: scope});
  }});
  const canonical = toNamespacedPath(await realpath(root));
  const key = createHash('sha256').update(Buffer.from(canonical, 'utf16le')).digest('hex');
  const record = join(process.env.LOCALAPPDATA, 'GIL', 'project-state-v1', key, '.gil', 'state.yaml');
  const bytes = await readFile(record);
  assert.ok(bytes.length > 0, 'new project record must be visible outside the package');
  evidence.projects.push({directory: join(process.env.LOCALAPPDATA, 'GIL', 'project-state-v1', key),
    file: record, sha256: createHash('sha256').update(bytes).digest('hex')});
  if (control) {
    assert.equal(await exists(control), false, 'unlisted directory must remain virtualized');
    evidence.controls.push({directory: control, packaged_restart_read: true, unpackaged_visible: false});
  } else {
    const binding = join(process.env.LOCALAPPDATA, 'GIL', 'monitor-bindings-v1', `${scope.slice(8)}.json`);
    const parsed = JSON.parse(await readFile(binding, 'utf8'));
    assert.ok(parsed.root, 'consent must be readable outside the package');
    evidence.binding = binding;
  }
}
await writeFile(resultPath, JSON.stringify(evidence, null, 2));
console.log('PASS: shared project records/Monitor binding, packaged restart, unlisted Local/Roaming controls remain private');
