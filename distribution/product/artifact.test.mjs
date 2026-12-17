import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdir, mkdtemp, readFile, readdir, rm, writeFile} from 'node:fs/promises';
import {execFileSync} from 'node:child_process';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {ARCHIVE_FLAGS} from '../codex/artifact.mjs';
import {PLATFORMS, PROFILES, cargoFeatures, checkCore, compatibility, developmentFeatures, profileFromFeatures, startKinds} from '../codex/compatibility.mjs';
import {checkDefaultTools, checkProductTools} from '../codex/tool-contract.mjs';
import {TARGETS, assertCoverage, collect, loadBundle, repository} from '../compliance/notices.mjs';
import {DARWIN, LINUX, LINUX_ARCHIVE_FLAGS, LINUX_FILES, LINUX_PREVIEW_PROFILE, LINUX_PROFILES, PROFILE, createLinuxTree, linuxChannel, verifyLinuxTree} from './artifact.mjs';
import {image} from './elf-fixture.mjs';
import {archiveMembers, png} from './verify-install.mjs';

test('the product profile is one explicit feature set, the same on both platforms', () => {
  assert.equal(PROFILE, 'product');
  assert.ok(PROFILES.includes(PROFILE));
  assert.equal(cargoFeatures(PROFILE), 'tracking-policy,exploration-flow,visual-authoring,product-safety');
  for (const excluded of ['runtime-testbed', 'recovery-auto-approval', 'all-features']) assert.ok(!cargoFeatures(PROFILE).includes(excluded));
  assert.equal(profileFromFeatures(developmentFeatures(PROFILE)), PROFILE);
  // Reads up to 11; a new project is written as 10 or 9 and no start writes 11.
  assert.deepEqual(compatibility(PROFILE).storage_format, {min: 4, max: 11});
  assert.deepEqual(startKinds(PROFILE), [{start_kind: 'tracked_scope', storage_format: 10}, {start_kind: 'image_reports', storage_format: 9}]);
  assert.equal(startKinds('exploration-flow'), undefined, 'existing profiles keep their receipts');
  // Existing profiles are unchanged by the addition (the Mac preview holds the world-first add-on since 2026-12-13).
  assert.equal(cargoFeatures('exploration-flow'), 'exploration-flow,world-cycles,visual-authoring,product-safety,self-model');
  assert.equal(cargoFeatures('default'), 'product-safety');
  assert.deepEqual(compatibility('exploration-flow').storage_format, {min: 4, max: 13});
});

test('a probe is checked against the platform it was packaged for', () => {
  const core = platform => ({schema_version: 1, product: 'gil_core', ...PLATFORMS[platform], ...compatibility(PROFILE)});
  checkCore(core('linux-x64'), PROFILE, 'linux-x64');
  checkCore(core('darwin-arm64'), PROFILE, 'darwin-arm64');
  checkCore(core('darwin-arm64'), PROFILE); // the default platform of every existing caller
  assert.throws(() => checkCore(core('linux-x64'), PROFILE, 'darwin-arm64'));
  assert.throws(() => checkCore(core('darwin-arm64'), PROFILE, 'linux-x64'));
  assert.throws(() => checkCore(core('linux-x64'), PROFILE, 'linux-arm64'), /unknown packaged platform/);
  assert.throws(() => checkCore(core('linux-x64'), 'exploration-flow', 'linux-x64'), 'a reduced build is not the Linux product');
});

test('each platform has its own target, archive, notice inventory and tar dialect', () => {
  assert.equal(LINUX.triple, 'x86_64-unknown-linux-gnu');
  assert.equal(DARWIN.triple, 'aarch64-apple-darwin');
  assert.notEqual(LINUX.archive, DARWIN.archive);
  assert.ok(TARGETS.includes(LINUX.notices.target));
  assert.notEqual(LINUX.notices.directory, 'distribution/compliance', 'the macOS inventory is never reused for Linux');
  // bsdtar-only options are not handed to GNU tar, and the other way round.
  for (const flag of ['--uid', '--gid', '--uname', '--gname', '--no-mac-metadata']) assert.ok(!LINUX_ARCHIVE_FLAGS.includes(flag), flag);
  for (const flag of ['--owner=0', '--group=0', '--numeric-owner', '--sort=name']) assert.ok(!ARCHIVE_FLAGS.includes(flag), flag);
  assert.deepEqual(LINUX_FILES, ['INSTALL.md', 'LICENSE', 'RUST-STDLIB-NOTICES.html', 'THIRD-PARTY-NOTICES.json', 'THIRD-PARTY-NOTICES.txt', 'bin/gil']);
});

test('the Linux tree is not assembled without its own reviewed notice inventory, and leaves no receipt', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'gil-product-artifact-'));
  try {
    const root = join(scratch, 'source');
    await mkdir(join(root, 'distribution/linux'), {recursive: true});
    await writeFile(join(root, 'LICENSE'), 'MIT\n');
    await writeFile(join(root, 'distribution/linux/INSTALL.md'), '# install\n');
    await writeFile(join(scratch, 'gil'), image());
    const output = join(scratch, 'out');
    await assert.rejects(createLinuxTree({root, binary: join(scratch, 'gil'), output, version: '0.2.0-preview.1',
      source: {head: '0'.repeat(40), dirty: false, files: 0, snapshot_sha256: '0'.repeat(64)}}));
    assert.ok(!(await readdir(output)).includes('release.json'), 'a failed assembly left a receipt');
    await assert.rejects(verifyLinuxTree(output), 'a tree without a receipt verified');
  } finally { await rm(scratch, {recursive: true, force: true}); }
});

test('inputs that are not the Linux Core are refused before anything is written', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'gil-product-artifact-'));
  try {
    const root = join(scratch, 'source');
    await mkdir(join(root, 'distribution/linux'), {recursive: true});
    await writeFile(join(root, 'LICENSE'), 'MIT\n');
    await writeFile(join(root, 'distribution/linux/INSTALL.md'), '# install\n');
    const cases = {
      'another-arch': image({machine: 183}), 'musl': image({interp: '/lib/ld-musl-x86_64.so.1'}),
      'unbundled': image({needed: ['libc.so.6', 'libwebkit2gtk-4.1.so.0'], versions: {'libc.so.6': ['GLIBC_2.17']}}),
      'mach-o': Buffer.concat([Buffer.from([0xcf, 0xfa, 0xed, 0xfe, 0x0c, 0x00, 0x00, 0x01]), Buffer.alloc(64)]),
    };
    for (const [name, bytes] of Object.entries(cases)) {
      await writeFile(join(scratch, name), bytes);
      const output = join(scratch, `out-${name}`);
      await assert.rejects(createLinuxTree({root, binary: join(scratch, name), output, version: '0.2.0-preview.1',
        source: {head: '0'.repeat(40), dirty: false, files: 0, snapshot_sha256: '0'.repeat(64)}}), `${name} was packaged`);
      assert.deepEqual(await readdir(output), [], `${name}: files were written before the refusal`);
    }
    await assert.rejects(createLinuxTree({root, binary: join(scratch, 'another-arch'), output: join(scratch, 'no-version')}), /compiled Core version/);
  } finally { await rm(scratch, {recursive: true, force: true}); }
});

test('the product tool contract refuses a catalog without the selection and approval surface', () => {
  assert.throws(() => checkProductTools([]));
  assert.throws(() => checkProductTools([{name: 'gil_start', inputSchema: {properties: {project_root: {type: 'string'}}, required: ['project_root']}}]));
  assert.equal(typeof checkDefaultTools, 'function');
});

test('the synthetic image used by the installed-binary check is a well-formed one-pixel PNG', () => {
  const bytes = png(91);
  assert.deepEqual([...bytes.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  assert.equal(bytes.toString('latin1', 12, 16), 'IHDR');
  assert.equal(bytes.readUInt32BE(16), 1); assert.equal(bytes.readUInt32BE(20), 1);
  assert.equal(bytes[24], 8); assert.equal(bytes[25], 0);
  assert.equal(bytes.toString('latin1', bytes.length - 8, bytes.length - 4), 'IEND');
  assert.equal(bytes.readUInt32BE(bytes.length - 4), 0xae426082, 'the fixed CRC of an empty IEND chunk');
  assert.notDeepEqual(png(91), png(92));
});

// Needs the locked dependencies restored (npm ci --prefix mcp-app, cargo fetch --locked), like the
// macOS inventory's own check. Offline; nothing is refreshed.
test('the committed Linux inventory is the Linux target graph, with its own platform packages and texts', async () => {
  const policy = JSON.parse(await readFile(join(repository, LINUX.notices.directory, 'notice-policy.json'), 'utf8'));
  assert.equal(policy.target, LINUX.triple);
  assertCoverage(policy, await collect(repository, {target: LINUX.triple}), LINUX.triple);
  const names = policy.packages.map(p => p.name);
  for (const linuxOnly of ['inotify', 'inotify-sys', 'mio']) assert.ok(names.includes(linuxOnly), `${linuxOnly} is in the Linux graph`);
  for (const other of ['fsevent-sys', 'windows-sys']) assert.ok(!names.includes(other), `${other} belongs to another platform's inventory`);
  // The macOS inventory does not cover this graph: it cannot stand in for the Linux one.
  const darwin = JSON.parse(await readFile(join(repository, 'distribution/compliance/notice-policy.json'), 'utf8'));
  assert.throws(() => assertCoverage(darwin, {...darwin, stdlib: undefined}, LINUX.triple));
  const bundle = await loadBundle(repository, LINUX.notices);
  const text = bundle.get('THIRD-PARTY-NOTICES.txt').toString('utf8');
  for (const p of policy.packages) for (const f of p.files) assert.ok(text.includes(`===== ORIGINAL LEGAL TEXT SHA-256 ${f.sha256} =====`), `${p.name}: ${f.path}`);
  assert.match(text, /^Target: x86_64-unknown-linux-gnu$/m);
});

test('the Linux tree assembles from the real inventory with exact members and modes, and a changed file no longer verifies', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'gil-product-artifact-'));
  try {
    // A synthetic ELF stands in for the Core: this checks the assembly, never an executable.
    await writeFile(join(scratch, 'gil'), image());
    const output = join(scratch, 'out');
    // No snapshot is handed in: the real repository's own is taken and rechecked after assembly.
    const receipt = await createLinuxTree({binary: join(scratch, 'gil'), output, version: '0.2.0-preview.1'});
    assert.match(receipt.source.head, /^[a-f0-9]{40}$/);
    assert.deepEqual(Object.fromEntries(receipt.files.map(file => [file.path, file.mode])),
      Object.fromEntries(LINUX_FILES.map(path => [path, path === LINUX.core ? 0o755 : 0o644])));
    assert.equal(receipt.publishable, false);
    assert.deepEqual(receipt.start_kinds, startKinds(PROFILE));
    await verifyLinuxTree(output);
    const install = await readFile(join(output, 'INSTALL.md'), 'utf8');
    assert.match(install, /unsigned development build/);
    for (const untrue of [/Claude Desktop is registered/i, /notari[sz]ed/i]) assert.doesNotMatch(install, untrue);
    await writeFile(join(output, 'unreviewed.txt'), 'extra');
    await assert.rejects(verifyLinuxTree(output), 'an extra file verified');
    await rm(join(output, 'unreviewed.txt'));
    await writeFile(join(output, 'INSTALL.md'), install + '\nedited\n');
    await assert.rejects(verifyLinuxTree(output), 'an edited file verified');
  } finally { await rm(scratch, {recursive: true, force: true}); }
});

test('the Linux preview is the macOS preview feature set, never the development product', () => {
  assert.equal(LINUX_PREVIEW_PROFILE, 'exploration-flow', 'the profile the macOS preview is built with');
  assert.deepEqual(LINUX_PROFILES, [PROFILE, LINUX_PREVIEW_PROFILE]);
  assert.equal(cargoFeatures(LINUX_PREVIEW_PROFILE), 'exploration-flow,world-cycles,visual-authoring,product-safety,self-model');
  assert.ok(!cargoFeatures(LINUX_PREVIEW_PROFILE).includes('tracking-policy'), 'no start-kind choice in the preview');
  assert.equal(startKinds(LINUX_PREVIEW_PROFILE), undefined);
  assert.deepEqual(linuxChannel(PROFILE), {channel: 'development_unsigned', publishable: false, guide: 'distribution/linux/INSTALL.md'});
  assert.deepEqual(linuxChannel(LINUX_PREVIEW_PROFILE), {channel: 'unsigned_preview', publishable: true, guide: 'distribution/linux/INSTALL-preview.md'});
  for (const other of ['default', 'visual-authoring', 'approved-plan', 'all-features']) assert.throws(() => linuxChannel(other), /Linux profile/);
});

test('the Linux preview tree carries its own install guide and receipt, and is not taken for the product', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'gil-product-artifact-'));
  try {
    await writeFile(join(scratch, 'gil'), image());
    const output = join(scratch, 'out');
    const receipt = await createLinuxTree({binary: join(scratch, 'gil'), output, version: '0.2.1-preview.33', profile: LINUX_PREVIEW_PROFILE});
    assert.deepEqual([receipt.profile, receipt.channel, receipt.publishable], [LINUX_PREVIEW_PROFILE, 'unsigned_preview', true]);
    assert.equal(receipt.cargo_features, cargoFeatures(LINUX_PREVIEW_PROFILE));
    assert.deepEqual(receipt.compatibility, compatibility(LINUX_PREVIEW_PROFILE));
    assert.equal(receipt.start_kinds, undefined);
    assert.equal((await verifyLinuxTree(output)).profile, LINUX_PREVIEW_PROFILE);
    const install = await readFile(join(output, 'INSTALL.md'), 'utf8');
    assert.equal(install, await readFile(join(repository, 'distribution/linux/INSTALL-preview.md'), 'utf8'), 'the preview guide, not the product one');
    assert.match(install, /unsigned preview/);
    for (const product of [/Tracked scope/, /start_kind/, /\.gilignore/, /development build/]) assert.doesNotMatch(install, product);
    for (const untrue of [/Claude Desktop is registered/i, /notari[sz]ed/i]) assert.doesNotMatch(install, untrue);
    // A receipt edited to name another profile, or to drop the preview channel, no longer verifies.
    const path = join(output, 'release.json'), original = await readFile(path, 'utf8');
    for (const edit of [{profile: 'approved-plan'}, {profile: PROFILE}, {publishable: false}, {channel: 'development_unsigned'}]) {
      await writeFile(path, JSON.stringify({...JSON.parse(original), ...edit}, null, 2) + '\n');
      await assert.rejects(verifyLinuxTree(output), `a receipt with ${JSON.stringify(edit)} verified`);
    }
  } finally { await rm(scratch, {recursive: true, force: true}); }
});

test('an archive that lists one member name twice is refused before extraction', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'gil-product-members-'));
  try {
    await mkdir(join(scratch, 'tree/bin'), {recursive: true});
    await writeFile(join(scratch, 'tree/bin/gil'), 'first');
    const tar = (...args) => execFileSync('/usr/bin/tar', args, {cwd: scratch, env: {...process.env, COPYFILE_DISABLE: '1'}});
    tar('-cf', 'once.tar', '-C', 'tree', '.');
    execFileSync('/usr/bin/gzip', ['-k', 'once.tar'], {cwd: scratch});
    assert.deepEqual(archiveMembers(join(scratch, 'once.tar.gz')).sort(), ['.', 'bin', 'bin/gil']);
    // The same name appended again: a later entry would replace the earlier one on extraction.
    await writeFile(join(scratch, 'tree/bin/gil'), 'second');
    tar('-cf', 'twice.tar', '-C', 'tree', '.');
    tar('-rf', 'twice.tar', '-C', 'tree', './bin/gil');
    execFileSync('/usr/bin/gzip', ['-k', 'twice.tar'], {cwd: scratch});
    assert.throws(() => archiveMembers(join(scratch, 'twice.tar.gz')), /more than once/);
  } finally { await rm(scratch, {recursive: true, force: true}); }
});
