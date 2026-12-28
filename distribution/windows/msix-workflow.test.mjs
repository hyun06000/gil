import test from 'node:test';
import {cargoFeatures} from '../codex/compatibility.mjs';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const workflow = await readFile(new URL('../../.github/workflows/windows-msix.yml', import.meta.url), 'utf8');
const device = workflow.slice(workflow.indexOf('  prepare-device-test:')).split(/\n(?=  [\w-]+:\n)/)[0];

test('device test export is opt-in, isolated from other modes and exports no private signing material', async () => {
  assert.match(workflow, /prepare_device_test:\n[\s\S]*?default: false\n\s+type: boolean/);
  assert.match(device, /inputs\.prepare_device_test && !inputs\.verify_only && !inputs\.build_store_package/);
  assert.match(device, /run-id: \$\{\{ inputs.device_run_id \}\}/);
  assert.match(device, /ref: \$\{\{ inputs.device_source_commit \}\}/);
  assert.ok(device.indexOf('Validate pinned candidate inputs') < device.indexOf('uses: actions/checkout'));
  const artifacts = device.slice(device.indexOf('          path: |')).split('          if-no-files-found:')[0];
  assert.deepEqual(artifacts.trim().split('\n').slice(1).map(s => s.trim()), [
    'target/msix-device-test/gil-device-test.msix',
    'target/msix-device-test/gil-device-test.cer',
    'target/msix-device-test/test-package-info.json',
    'target/msix-device-test/checksums.txt',
  ]);
  const script = await readFile(new URL('./msix/prepare-device-test.ps1', import.meta.url), 'utf8');
  assert.match(script, /-KeyExportPolicy NonExportable/);
  assert.match(script, /finally \{[\s\S]*-DeleteKey -ErrorAction Stop/);
  assert.doesNotMatch(script, /Export-PfxCertificate|\.pfx|cargo build|Invoke-WebRequest/);
  assert.match(script, /\$actual.OuterXml -cne \$expected.OuterXml/);
  assert.match(script, /\$sourceHash = \$env:SOURCE_SHA256/);
  assert.match(script, /\$receipt.workflow_run -ne/);
  assert.match(script, /Smart App Control enforcement/);
});

test('Store packaging requires a separate manual opt-in and verification-only takes precedence', () => {
  assert.match(workflow, /build_store_package:\n[\s\S]*?default: false\n\s+type: boolean/);
  for (const name of ['package', 'verify-store-windows11']) {
    const job = workflow.slice(workflow.indexOf(`  ${name}:`)).split(/\n(?=  [\w-]+:\n)/)[0];
    assert.match(job, /if: \$\{\{ github\.event_name == 'workflow_dispatch' && inputs\.build_store_package && !inputs\.verify_only \}\}/);
  }
});

test('Windows 11 validates the exact Store candidate binaries with provenance and digest checks', () => {
  const job = workflow.slice(workflow.indexOf('  verify-store-windows11:')).split(/\n(?=  [\w-]+:\n)/)[0];
  assert.match(job, /needs: package/);
  assert.match(job, /runs-on: windows-11-arm/);
  assert.match(job, /name: gil-msix-store-upload-\$\{\{ inputs.version \}\}/);
  assert.match(job, /\$receipt.source_commit -ne \$env:GITHUB_SHA/);
  assert.match(job, /\$receipt.version -ne \$env:VERSION/);
  for (const hash of ['msix_sha256', 'executable_sha256', 'start_executable_sha256']) assert.ok(job.includes(`$receipt.${hash}`));
  assert.match(job, /test-msix-ci\.ps1 -Exe \$exe -StartExe \$start -Version \$env:VERSION -ExpectedBinaryVersion \$env:GIL_MSIX_CORE_VERSION -EvidencePath/);
  assert.match(job, /path: target\/msix-verification\/evidence\.json/);
  assert.doesNotMatch(job, /cargo build|build-msix\.ps1|gh release|secrets\./);
});

test('selective verification is opt-in and transfers only x64 test binaries and evidence, never a package or signing material', () => {
  assert.match(workflow, /verify_only:\n[\s\S]*?default: false\n\s+type: boolean/);
  const job = workflow.slice(workflow.indexOf('  verify-selective-virtualization:'));
  assert.match(job, /if: \$\{\{ github\.event_name == 'workflow_dispatch' && inputs\.verify_only \}\}/);
  assert.match(job, /test-msix-ci\.ps1[^\n]+-EvidencePath/);
  assert.match(job, /cargo test --locked -p gil --no-fail-fast\n/);
  assert.match(job, /cargo build --locked -p gil --all-targets/);
  assert.match(job, /path: target\/msix-verification\/evidence\.json\n/);
  assert.match(job, /runs-on: windows-11-arm/);
  assert.match(job, /needs: verify-selective-virtualization/);
  assert.match(job, /name: msix-ci-x64-binaries/);
  assert.match(job, /retention-days: 1\n/);
  assert.doesNotMatch(job, /build-msix\.ps1|store-upload|\.pfx|\.cer|gh release|secrets\./);
});

test('manual MSIX build cannot publish a release or use a development Store identity fallback', () => {
  assert.match(workflow, /on:\n  workflow_dispatch:/);
  assert.doesNotMatch(workflow, /^  (push|pull_request|schedule):/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.doesNotMatch(workflow, /contents: write|gh release|git push|secrets\.|GH_TOKEN|GITHUB_TOKEN/);
  assert.match(workflow, /persist-credentials: false/);
  assert.match(workflow, /GIT_CONFIG_KEY_0: core\.autocrlf\n\s+GIT_CONFIG_VALUE_0: 'false'/,
    'Windows checkout must preserve LF for the embedded UI build anchors');
  assert.match(workflow, /throw 'Real Partner Center identity repository variables are required/);
  assert.doesNotMatch(workflow, /else \{ 'GIL.Dev' \}/);
});

test('tested product build precedes unsigned packaging, and artifact allowlist excludes certificates', () => {
  assert.equal(workflow.match(/GIL_MSIX_FEATURES: '([^']+)'/)[1], cargoFeatures('exploration-flow'));
  assert.match(workflow, /GIL_BUILD_VERSION: \$\{\{ env.GIL_MSIX_CORE_VERSION \}\}/);
  assert.match(workflow, /cargo build .*--release .*--features \$env:GIL_MSIX_FEATURES/);
  assert.match(workflow, /core_version = \$env:GIL_MSIX_CORE_VERSION/);
  assert.match(workflow, /\$receipt.core_version -cne \$env:GIL_MSIX_CORE_VERSION/);
  const check = workflow.indexOf('./distribution/windows/msix/test-msix-ci.ps1');
  const pack = workflow.indexOf('./distribution/windows/msix/build-msix.ps1');
  assert.ok(check >= 0 && check < pack);
  assert.doesNotMatch(workflow.slice(pack), /-SignWithPfx|\.pfx|\.cer/);
  const storeJob = workflow.slice(workflow.indexOf('  package:')).split(/\n(?=  [\w-]+:\n)/)[0];
  const artifacts = storeJob.slice(storeJob.indexOf('          path: |')).split('          if-no-files-found:')[0];
  assert.deepEqual(artifacts.trim().split('\n').slice(1).map(s => s.trim()), [
    'target/msix-submission/gil-store-upload.msix',
    'target/msix-submission/build-info.json',
    'target/msix-submission/checksums.txt',
  ]);
  assert.match(workflow, /source_commit = \$env:GITHUB_SHA/);
  assert.match(workflow, /msix_sha256 = \$hash/);
});
