// The repository update feed is metadata for macOS polling and manual Linux updates. Shape only.
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {compareVersion} from './update-policy.mjs';

const feed = JSON.parse(await readFile(new URL('../update-feed.json', import.meta.url), 'utf8'));

test('update feed has exactly the published shape and one entry per supported platform', async () => {
  assert.deepEqual(Object.keys(feed).sort(), ['note', 'platforms', 'schema', 'updated']);
  assert.equal(feed.schema, 1);
  assert.match(feed.updated, /^\d{4}-\d{2}-\d{2}$/);
  assert.deepEqual(Object.keys(feed.platforms).sort(), ['darwin-arm64', 'linux-x64']);
  for (const [platform, entry] of Object.entries(feed.platforms)) {
    assert.deepEqual(Object.keys(entry).sort(), ['install_doc', 'notes', 'release_url', 'version'], platform);
    compareVersion(entry.version, entry.version); // strict semver, throws otherwise
    for (const key of ['release_url', 'install_doc']) {
      const url = new URL(entry[key]);
      assert.equal(url.protocol, 'https:', `${platform}.${key} must be https`);
      assert.equal(url.hostname, 'github.com');
    }
    assert.ok(entry.notes.length > 0 && entry.notes.length <= 2000);
  }
});

test('each feed entry links to its exact release and current installation steps', async () => {
  const install = await readFile(new URL('../../INSTALL.md', import.meta.url), 'utf8');
  const guide = await readFile(new URL('../INSTALL-GUIDE.md', import.meta.url), 'utf8');
  const mac = await readFile(new URL('./prepare-gitless-macos.sh', import.meta.url), 'utf8');
  for (const [platform, entry] of Object.entries(feed.platforms)) {
    const linux = platform === 'linux-x64';
    const tag = 'v' + entry.version;
    const base = 'https://github.com/hyun06000/gil-marketplace/releases';
    assert.equal(entry.release_url, `${base}/tag/${tag}`);
    assert.equal(entry.install_doc, 'https://github.com/hyun06000/gil/blob/main/INSTALL.md' + (linux ? '#linux' : ''));
    const archive = `gil-${linux ? 'linux-x64' : 'codex-macos-arm64'}-${entry.version}.tar.gz`;
    const url = `${base}/download/${tag}/${archive}`;
    if (linux) {
      assert.ok(install.includes(url));
      assert.ok(install.includes('## Linux'));
      assert.ok(install.includes(`${archive}" | sha256sum -c -`));
    } else {
      assert.equal(entry.version, mac.match(/^version=(\S+)$/m)?.[1]);
      assert.ok(mac.includes(`url=${url}`));
      assert.ok(guide.includes(entry.release_url));
    }
  }
});
