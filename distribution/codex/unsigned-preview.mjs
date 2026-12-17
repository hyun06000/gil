// Maintainer-only opt-in preview staging. No downloads, installs, signing, security overrides or publishing.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {chmod, mkdir, mkdtemp, readFile, realpath, rm, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {ARCHIVE_FLAGS, CLAUDE_MANIFEST, CORE, MANIFEST, hash, inventory, verifyPayload, verifyTree} from './artifact.mjs';
import {compareVersion, validateRecord} from './update-policy.mjs';
import {smoke} from './smoke.mjs';
import {compatibility, developmentFeatures, startKinds} from './compatibility.mjs';

const json = value => JSON.stringify(value, null, 2) + '\n';
const sourceKeys = ['dirty', 'files', 'head', 'snapshot_sha256'];
export const TRUST = Object.freeze({developer_id: 'not_provided', notarization: 'not_performed',
  clean_machine_install: 'deferred_not_passed', automatic_update: 'not_authorized',
  os_security_override: 'prohibited', publication: 'requires_separate_approval'});
const notice = (version, profile = 'default') => `# GIL ${version} — unsigned opt-in preview candidate

macOS Apple Silicon only, for Codex and Claude Code (Claude Desktop). Not a stable release; not yet published.
No Apple Developer ID signature or notarization is provided. Ad-hoc code signing may be present.
Fresh-Mac installation is deferred, NOT passed. macOS may refuse to run this software.
Do not disable Gatekeeper or remove quarantine to install it. Stop if the OS blocks execution.
SHA-256 checks integrity; it does not authenticate the publisher or replace Apple's checks.
Install/update only after informed user approval through the verified Plugin channel.
The installed runtime needs no Node, npm, Cargo, Homebrew or separate Companion app.
Core, MCP tools and Monitor UI are bundled; a successful tool response is not proof of visible fullscreen.
Windows and Intel Macs are not accepted targets of this preview. Codex and Claude Code install from the same
extracted root (.agents/plugins and .claude-plugin catalogs); each Host's on-screen Monitor is accepted separately.
Removing the Plugin must not remove a Project or its .gil records.
See release.json for exact bytes and source; publication remains a separate reviewed operation.
` + (profile === 'visual-authoring' ? `
Image reports: action surface 2, storage formats 4..5, macOS Apple Silicon only.
New image projects use format 5. Existing projects are NOT automatically converted.
Back up and verify recovery with separate consent before requesting consent to apply migration.
Older Plugins cannot write format 5. Downgrading the Plugin does not downgrade project records.
Keep original backups; installing this Plugin does not authorize migration of any project.
` : profile === 'exploration-flow' ? `
EXPERIMENTAL exploration-flow + world-cycles + visual-authoring + product-safety + self-model. Action surface 2. New image-report projects use format 13. Earlier previews cannot open these records.
New Chains use stable approved requirements with multiple small Experiments and original-record reads.
Use a NEW EMPTY TEST PROJECT. Existing Chains are NOT automatically converted.
Older approved-plan runtimes REFUSE exploration-marked records, even within format 7.
Downgrading the Plugin does not downgrade records; keep the exploration runtime for these test projects.
Older previews may refuse records that carried a failure forward or began with a Survey.
No automatic requirement completion or provisional-answer store. Human closing approval remains required.
Going back after a closed failure is declared by the model with gil_revisit and waits for no approval; the files it
replaces are kept under .gil/revisit-preserved. After a failed Step-level Outcome the model may instead keep the
world and open a new Hypothesis on it (carry_forward); Cycle and Chain going back are unchanged.
General restore and Step revisit remain blocked.
Every new project begins with Survey and Explore before the Interview (gil_start begin_with: survey is optional).
Self keeps project knowledge and memory. Check disputed observations against original evidence and review remaining goals before closing.
` : profile === 'product' ? `
PRODUCT build: one executable with every currently approved feature; action surface 2, readable storage formats 4..11.
A NEW project is one of two kinds, chosen by the user and never converted later:
- tracked scope: the user approves the exact .gilignore in the GIL Monitor before anything is archived, and can
  change the scope later with the same approval. Reports cannot hold image attachments; restoring or revisiting
  work files is refused in such a project. New records use format 10.
- image reports: reports can hold PNG visuals. Created at once on verified private local storage, observing the
  whole folder; no tracked-scope approval. New records use format 9.
No start writes format 11. Existing projects keep the kind and storage they were started with and are NOT
automatically converted; format transitions stay explicit and per project. Older runtimes REFUSE these records,
and downgrading the Plugin does not downgrade them: keep this runtime for projects it started.
Approved plans, requirement-linked Experiments and original record reads are included. Human approval in the
Monitor remains required where the contract says so; chat is never approval. Going back after a closed failure is
declared by the model with gil_revisit and waits for no approval; the files it replaces are kept under .gil/revisit-preserved.
` : profile === 'approved-plan' ? `
EXPERIMENTAL approved-plan + visual-authoring; action surface 2, readable storage formats 4..7.
New projects use a Chain and Monitor-approved plan (format 7). Existing records are NOT automatically converted.
Use a new empty test folder for the approval workflow. Closing Verify requires the bound plan document
and separate file evidence. Going back after a closed failure (gil_revisit) waits for no approval;
general restore and Step revisit remain blocked. Older runtimes may refuse these
records; installing an older Plugin never downgrades project records.
` : '');

function checkProfile(receipt, profile) {
  compatibility(profile); // Reject unknown profiles, never infer permission from a feature flag.
  assert.deepEqual(receipt.development_features ?? [], developmentFeatures(profile),
    'candidate profile must explicitly match the reviewed development tree');
  assert.deepEqual(receipt.compatibility, compatibility(profile));
  assert.equal(receipt.migration, profile === 'default' ? 'none' : 'requires_review');
}
const candidateProfile = receipt => receipt.schema === 3 ? receipt.runtime_profile : 'default';

function checkVersion(version) {
  assert.ok(typeof version === 'string' && version.length < 80
    && /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)-preview\.[1-9]\d*$/.test(version),
  'unsigned candidates require an explicit X.Y.Z-preview.N version');
}
function checkSource(source) {
  assert.deepEqual(Object.keys(source ?? {}).sort(), sourceKeys);
  assert.equal(source.dirty, false, 'dirty development trees cannot become preview candidates');
  assert.match(source.head, /^[a-f0-9]{40}$/);
  assert.match(source.snapshot_sha256, /^[a-f0-9]{64}$/);
  assert.ok(Number.isSafeInteger(source.files) && source.files > 0);
}
export async function verifyUnsignedTree(root) {
  // Inventory first rejects symlinks, including a symlinked receipt.
  const all = await inventory(root);
  assert.equal(all.find(f => f.path === 'release.json')?.mode, 0o644);
  const receipt = JSON.parse(await readFile(join(root, 'release.json')));
  assert.ok([2, 3].includes(receipt.schema));
  assert.deepEqual(Object.keys(receipt).sort(), ['binary_origin', 'channel', 'files', 'platform', 'plugin',
    'publishable', 'schema', 'source', 'trust', 'version',
    ...(receipt.schema === 3 ? ['runtime_profile', 'compatibility', 'migration'] : []),
    // Only the product build starts two kinds of new project; its receipt states what each one writes.
    ...(receipt.schema === 3 && receipt.runtime_profile === 'product' ? ['start_kinds'] : [])].sort());
  if (receipt.schema === 3) {
    assert.ok(['visual-authoring', 'approved-plan', 'exploration-flow', 'product'].includes(receipt.runtime_profile));
    assert.deepEqual(receipt.compatibility, compatibility(receipt.runtime_profile));
    assert.equal(receipt.migration, 'requires_review');
    assert.deepEqual(receipt.start_kinds, startKinds(receipt.runtime_profile), 'receipt and profile disagree on the kinds of new project');
  }
  assert.equal(receipt.channel, 'preview_unsigned');
  assert.equal(receipt.publishable, false, 'staging does not authorize publication');
  assert.equal(receipt.platform, 'darwin-arm64');
  assert.equal(receipt.plugin, 'gil-companion-prototype');
  assert.equal(receipt.binary_origin, 'preserved_from_verified_development_tree; CI provenance review still required');
  assert.deepEqual(receipt.trust, TRUST);
  checkSource(receipt.source); checkVersion(receipt.version);
  await verifyPayload(root, receipt);
  assert.equal(await readFile(join(root, 'PREVIEW.md'), 'utf8'), notice(receipt.version, candidateProfile(receipt)));
  return receipt;
}

export async function stageUnsigned({input, output, version, profile = 'default'}) {
  checkVersion(version);
  const before = await verifyTree(input);
  checkProfile(before, profile);
  checkSource(before.source);
  assert.ok(compareVersion(version, before.version.split('+')[0]) > 0,
    'candidate must sort after the input development version');
  // A new tree only. Do not rewrite a development receipt or installed cache in place.
  await mkdir(output, {recursive: false, mode: 0o755});
  for (const file of before.files) {
    let bytes = await readFile(join(input, file.path));
    assert.equal(hash(bytes), file.sha256, 'input changed during staging');
    if (file.path === MANIFEST || file.path === CLAUDE_MANIFEST) {
      const manifest = JSON.parse(bytes);
      manifest.version = version; // Only output metadata changes; Core and Skill identities stay put.
      bytes = Buffer.from(json(manifest));
    } else if (file.path === 'PREVIEW.md') bytes = Buffer.from(notice(version, profile));
    const path = join(output, file.path);
    await mkdir(dirname(path), {recursive: true});
    await writeFile(path, bytes, {flag: 'wx', mode: file.mode});
    await chmod(path, file.mode);
  }
  assert.deepEqual(await verifyTree(input), before, 'input changed during staging');
  const receipt = {schema: profile === 'default' ? 2 : 3, channel: 'preview_unsigned', publishable: false,
    ...(profile === 'default' ? {} : {runtime_profile: profile,
      compatibility: compatibility(profile), migration: 'requires_review'}),
    ...(startKinds(profile) ? {start_kinds: startKinds(profile)} : {}),
    platform: before.platform, plugin: before.plugin, version, source: before.source,
    binary_origin: 'preserved_from_verified_development_tree; CI provenance review still required',
    trust: {...TRUST}, files: await inventory(output)};
  await writeFile(join(output, 'release.json'), json(receipt), {flag: 'wx', mode: 0o644});
  await chmod(join(output, 'release.json'), 0o644);
  await verifyUnsignedTree(output);
  return receipt;
}

export async function prepare({input, output, version, profile = 'default'}) {
  assert.equal(process.platform, 'darwin'); assert.equal(process.arch, 'arm64');
  checkVersion(version);
  const prior = await verifyTree(input);
  checkProfile(prior, profile);
  checkSource(prior.source);
  // Capture the exact trusted-input inventory; evidence files are not blindly copied or accepted.
  const priorFiles = await inventory(input);
  await mkdir(output, {recursive: false});
  const marketplace = join(output, 'marketplace');
  const receipt = await stageUnsigned({input, output: marketplace, version, profile});
  const archiveName = `gil-codex-macos-arm64-${version}.tar.gz`;
  const archive = join(output, archiveName);
  execFileSync('/usr/bin/tar', ['-czf', archive, ...ARCHIVE_FLAGS, '-C', marketplace, '.'],
    {env: {...process.env, COPYFILE_DISABLE: '1'}, stdio: 'pipe', timeout: 30000});
  const extracted = await realpath(await mkdtemp(join(output, 'roundtrip-')));
  try {
    // Extract only the archive we just created from the validated allowlist.
    execFileSync('/usr/bin/tar', ['-xzf', archive, '-C', extracted], {stdio: 'pipe', timeout: 30000});
    await verifyUnsignedTree(extracted);
    assert.deepEqual(await inventory(extracted), await inventory(marketplace));
    const check = await smoke(extracted, undefined, verifyUnsignedTree, profile);
    const archiveHash = hash(await readFile(archive));
    const record = validateRecord({schema: 1, plugin: receipt.plugin, platform: receipt.platform, version,
      source_commit: receipt.source.head, source_snapshot_sha256: receipt.source.snapshot_sha256,
      archive_sha256: archiveHash, core_sha256: receipt.files.find(f => f.path === CORE).sha256,
      ui_sha256: check.ui_sha256, compatibility: {
        protocol: check.core.protocol, action_surface: check.core.action_surface,
        storage_format: check.core.storage_format,
        // Current reviewed Monitor wire contract, not a capability inferred from tool count.
        monitor_view_schema: {min: 1, max: 1}, node_detail_schema: {min: 1, max: 1}},
      migration: profile === 'default' ? 'none' : 'requires_review'});
    assert.deepEqual(record.compatibility, compatibility(profile));
    assert.deepEqual(await inventory(input), priorFiles, 'input changed during acceptance');
    await verifyUnsignedTree(marketplace);
    await writeFile(join(output, 'SHA256SUMS'), `${archiveHash}  ${archiveName}\n`, {flag: 'wx'});
    await writeFile(join(output, 'update-record.json'), json(record), {flag: 'wx'});
    const evidence = {schema: 1, channel: 'preview_unsigned', publishable: false, version, profile,
      source: receipt.source, archive_sha256: archiveHash, trust: {...TRUST}, roundtrip: 'passed', smoke: check,
      limits: 'Local protocol and integrity only. CI provenance, Host install/UI, remote publication and fresh Mac are separate.'};
    await writeFile(join(output, 'checks.json'), json(evidence), {flag: 'wx'});
    return evidence;
  } finally {
    await rm(extracted, {recursive: true, force: true}); // Only this invocation's temporary roundtrip directory.
  }
}

export async function main(args = process.argv.slice(2)) {
  try {
    if (args.length === 2 && args[0] === 'verify') {
      const receipt = await verifyUnsignedTree(resolve(args[1]));
      console.log(json({integrity: 'passed', channel: receipt.channel, version: receipt.version, publishable: false}));
    } else if ((args.length === 4 || (args.length === 5 && ['--visual-authoring', '--approved-plan', '--exploration-flow', '--product'].includes(args[4]))) && args[0] === 'prepare') {
      const result = await prepare({input: resolve(args[1]), version: args[2], output: resolve(args[3]),
        profile: args.length === 5 ? args[4].slice(2) : 'default'});
      console.log(json({channel: result.channel, version: result.version, publishable: false,
        archive_sha256: result.archive_sha256, tools: result.smoke.tools}));
    } else {
      console.error('Usage: unsigned-preview.mjs prepare <reviewed-tree> <X.Y.Z-preview.N> <new-output> [--visual-authoring|--approved-plan|--exploration-flow|--product] | verify <tree>');
      return 2;
    }
    return 0;
  } catch {
    console.error('Unsigned preview preparation/verification failed. No install or publication attempted; preserve partial output for diagnosis.');
    return 1;
  }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = await main();
