import {mountVisuals} from '../mcp-app/visuals.mjs'
const items=[
 ['crop',1000,1000,'Center crop · 0 of 4 details readable','Center 1,000 pixels of the original poster'],
 ['original',2000,1000,'Restored poster · SHA-256 matches the original','Original PNG recovered by Revisit'],
 ['layout',1600,1600,'Rearranged poster · 4 of 4 details readable','Square render from the editable artwork']
]
// Supply the same image records and byte chunks as the MCP transport, entirely offline.
export function evidence(el,scope,owner){
 const match=/^step:C([234])\/S([34])$/.exec(owner.ref)
 if(!match)return ()=>{}
 const [key,width,height,caption,source_description]=items[+match[1]-2]
 const asset_id=String(+match[1]-1)
 const {src,digest:sha256}=posters[key]
 const bytes=atob(src.split(',')[1])
 const base={schema_version:1,scope_id:scope,owner}
 const item={asset_id,width,height,caption,alt:caption,source_description,sha256,byte_length:bytes.length,
  origin_step_ref:'step:C'+match[1]+'/S3',mime_type:'image/png',source_kind:'generated',
  purpose:match[1]==='3'?'Verify file recovery':'Check readability of all four event details'}
 // Reserve space before the asynchronous image check so the graph stays in view.
 el.style.minHeight='400px'
 return mountVisuals(el,scope,owner,async(name,args)=>{
   if(name==='gil_monitor_report_visuals')return {...base,state:match[2]==='3'?'attached':'references',uses:[item]}
   if(name!=='gil_monitor_report_image'||args.asset_id!==asset_id)throw Error('Unknown evidence')
   const {offset}=args,end=Math.min(bytes.length,offset+256*1024)
   return {...base,asset_id,sha256,offset,mime_type:item.mime_type,total_bytes:bytes.length,
     data_base64:btoa(bytes.slice(offset,end)),next_offset:end===bytes.length?null:end}
 })
}
