import {readFile,writeFile,mkdir} from 'node:fs/promises'
import {createHash} from 'node:crypto'
import {resolve} from 'node:path'
import {createRequire} from 'node:module'
const root=import.meta.dirname
const read=p=>readFile(resolve(root,p),'utf8')
const {build}=createRequire(resolve(root,'../mcp-app/package.json'))('esbuild')
const out=resolve(process.argv[2]||'demo-out')
await mkdir(out,{recursive:true})
const files={}
for(const [name,digest] of Object.entries({
 original:'2bae7fbda616c87c5a9fa8569e73962963716559829bfc469c0096da5857c45e',
 crop:'fa6d319760188912888b35bf48f2bcccf0981c403984ca9d0e9b15165e128baa',
 layout:'08d67b9d126bfbd513010f1c2fbae35231dc1c133cebd50eb0569d23751af10e'
})){
 const bytes=await readFile(resolve(root,'assets',name+'.png'))
 if(createHash('sha256').update(bytes).digest('hex')!==digest)throw Error('Evidence mismatch: '+name)
 files[name]={digest,src:'data:image/png;base64,'+bytes.toString('base64')}
}
const js=await build({entryPoints:[resolve(root,'main.mjs')],bundle:true,write:false,format:'iife',platform:'browser',minify:true,legalComments:'inline'})
const monitor=(await read('../ui/index.html')).match(/<main id="gil-companion">[\s\S]*?<\/main>/)[0]
const css=await read('../ui/companion.css')+'\n'+await read('../mcp-app/monitor.css')+await read('demo.css')
const script='const posters='+JSON.stringify(files)+';'+js.outputFiles[0].text
const html='<!-- '+await read('../LICENSE')+' -->\n'+(await read('index.html')).replace('<!--monitor-->',()=>monitor)
 .replace('<!--styles-->',()=>'<style>'+css+'</style>')
 .replace('<!--scripts-->',()=>'<script>'+script.replace(/<\/script/gi,'<\\/script')+'</script>')
await writeFile(resolve(out,'index.html'),html)
