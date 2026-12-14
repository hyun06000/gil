import assert from 'node:assert/strict'
import {lstat, readdir, readFile} from 'node:fs/promises'
import {resolve} from 'node:path'
import {Script} from 'node:vm'

const directory = resolve(process.argv[2] || 'demo-out')
assert.ok((await lstat(directory)).isDirectory())
assert.deepEqual(await readdir(directory), ['index.html'], 'Publish only the standalone demo')
const file = resolve(directory, 'index.html')
const stat = await lstat(file)
assert.ok(stat.isFile() && stat.nlink === 1, 'Expected a regular, unlinked file')
const html = await readFile(file, 'utf8')
assert.ok(html.includes(await readFile(new URL('../LICENSE', import.meta.url), 'utf8')))
assert.match(html, /<main id="gil-companion">/)
assert.match(html, /id="chat"/)
assert.doesNotMatch(html, /<!--(?:styles|monitor|scripts)-->|file:\/\/|\/Users\/|\/home\/runner\/|\.gil\//)
const markup = html.replace(/<script>[\s\S]*?<\/script>/gi, "")
assert.doesNotMatch(markup, /<(?:script|iframe|img)\b[^>]*\bsrc=["'](?!data:)|<link\b[^>]*href=["'](?!data:)/i)
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/gi)]
assert.equal(scripts.length, 1)
new Script(scripts[0][1])
for (const name of ['original', 'crop', 'layout']) {
  const png = await readFile(new URL('./assets/' + name + '.png', import.meta.url))
  assert.ok(html.includes('data:image/png;base64,' + png.toString('base64')), name)
}
console.log('Verified standalone index.html (' + stat.size + ' bytes)')
