import {setLocale} from '../ui/locale.js'
import {position,handoff} from './scenario.mjs'
import {evidence} from './visuals.mjs'

const $=s=>document.querySelector(s)
const mobile=matchMedia('(max-width: 760px)')
const reduced=matchMedia('(prefers-reduced-motion: reduce)')
const stages=['Plan','Failed crop','Revisit','New session','Retry','Evidence']
const counts=[3,9,14,14,19,19]
const refs=['step:C1/S3','step:C2/S4','step:C3/S3','step:C3/S3','step:C4/S3','step:C2/S3']
const titles={original:'Original poster',crop:'Center crop',layout:'New layout'}
const replies=['Review the plan in GIL Monitor','Use Revisit to restore the original poster.','Start a new Codex session','Continue.','Open the failed crop in GIL Monitor','Compare the two attempts']
const hints=[
 'GIL restores files while keeping a record of failed attempts.',
 'The crop lost all four details. Use Revisit to restore the original.',
 'The original is back. Start a fresh chat in the same project.',
 'The chat is empty. GIL still has all 14 steps. Send “Continue.”',
 'The new layout passed. Open the earlier failure at C2/S3.',
 'C2/S3 lost all four details. C4/S3 keeps all four. Both images remain on the graph.'
]
let data=position(3),phase=0,monitor,run=0
const wait=ms=>new Promise(resolve=>setTimeout(resolve,reduced.matches?0:ms))
window.GIL_HOST={
 listProjects:async()=>[{scope_id:'fixture:night-waves',label:'Night Waves',origin:'fixture'}],
 loadView:async()=>data.view,
 loadDetail:async(_,ref)=>data.details[ref]||null,
 mountVisuals:evidence
}
function compare(keys){
 $('#caption').textContent=keys.map(k=>titles[k]).join('  /  ')
 $('#large').replaceChildren(...keys.map(k=>{
   const img=new Image();img.alt=titles[k];img.src=posters[k].src;return img
 }))
 $('dialog').showModal()
}
$('#close').onclick=()=>$('dialog').close()
$('dialog').onclick=e=>{if(e.target===$('dialog'))$('dialog').close()}
$('#compare').onclick=()=>compare(phase>=4?['crop','layout']:['original','crop'])
const pic=k=>'<button class="poster '+k+'" data-image="'+k+'"><img src="'+posters[k].src+'" alt="'+titles[k]+'"></button>'
const user=s=>'<div class="bubble">'+s+'</div>'
const log=s=>'<div class="log">📝 &nbsp;'+s+'</div>'
const table=ok=>'<table><thead><tr><th>Event details</th><th>Result</th></tr></thead><tbody>'+['Name · NIGHT WAVES FESTIVAL','Date · 12.24','Time · 19:00','Location · SEOUL'].map(s=>'<tr><td>'+s+'</td><td class="'+(ok?'pass':'fail')+'">'+(ok?'✓ Readable':'× Cut off')+'</td></tr>').join('')+'</tbody></table>'
const messages=[
 user('Make this poster square. Try a center crop first. Keep the event name, date, time and location readable.')+
 pic('original')+log('Opened GIL Monitor')+
 '<p>I’ll try a 1,000 × 1,000 crop and check each detail. If any text is missing, I’ll save the failed result and wait for your next instruction.</p><p>Review the plan in <b>GIL Monitor</b> to start.</p>',
 log('Plan approved · Center crop')+'<h2>Center crop <span class="fail">× Failed</span></h2>'+pic('crop')+table(false)+
 '<p>The artwork is intact, but all four details were outside the crop. I saved the failed image in GIL.</p><p>Send the reply below to return to the original.</p>',
 user(replies[1])+log('GIL · Revisit')+'<h2>Original restored <span class="pass">✓</span></h2>'+pic('original')+
 '<p>The 2,000 × 1,000 file matches the original byte for byte. The failed crop is still attached to <b>step:C2/S3</b>.</p><p>Open a new session to pick up from the project record.</p>',
 '',
 log('Verified the new layout')+'<h2>Square poster <span class="pass">✓ Passed</span></h2>'+pic('layout')+table(true)+
 '<p>All four details fit. <span class="next-node">Open <b>C2/S3</b> to see what GIL kept from the first attempt.</span></p>',
 '<h2>Why the crop failed</h2><p>The crop cut off the name on the left and the date, time and city on the right. Moving the text fixed it. Opening this record leaves the new layout intact.</p>'
]
$('#messages').onclick=async e=>{
 const ref=e.target.closest('[data-record]')?.dataset.record
 if(ref){
   const id=run
   panel(true)
   monitor.expandCycle('cycle:'+ref.split(':')[1].split('/')[0])
   await monitor.selectStep(ref)
   if(id===run){focusGraph(ref);revealReport()}
   return
 }
 const k=e.target.closest('[data-image]')?.dataset.image
 if(k)compare([k])
}
function contextSummary(){
 const records=handoff(data.details).map(({ref,title,summary})=>
   '<p><button data-record="'+ref+'">'+ref.slice(5)+' · '+title+' ↗</button><br>'+summary+'</p>'
 ).join('')
 return user(replies[3])+log('Read two verification reports from GIL')+
   '<div class="records">'+records+'</div>'+
   '<p>I’ll use the original artwork and move the text above and below it. Then I’ll check the name, date, time and location again.</p>'
}
function chat(i){
 $('#chat .badge').textContent=i<3?'Codex · Session 1':'Codex · Session 2'
 const history=i<3?messages.slice(0,i+1):i===3?[]:[contextSummary(),...messages.slice(4,i+1)]
 $('#messages').innerHTML=history.map(m=>'<article>'+m+'</article>').join('')
 const box=$('#messages')
 box.scrollTop=box.scrollHeight
 Promise.all([...box.querySelectorAll('img')].map(img=>img.decode().catch(()=>{}))).then(()=>{
   if(phase===i)box.scrollTop=box.scrollHeight
 })
}
function revealReport(){
 const target=phase===0?$('#plan'):$('.map')
 const scroller=$('#panel')
 if(!scroller.clientHeight)return
 const delta=target.getBoundingClientRect().top-scroller.getBoundingClientRect().top
 if(phase===0){
   if($('#approve').getBoundingClientRect().bottom>scroller.getBoundingClientRect().bottom)
     scroller.scrollTop+=Math.min(delta, $('#approve').getBoundingClientRect().bottom-scroller.getBoundingClientRect().bottom+26)
 }else scroller.scrollTop+=delta-14
}
function panel(on){
 document.body.classList.toggle('selected',on)
 $('#switch').textContent=on?'Chat':'Monitor'
 if(!on && mobile.matches && phase===5)$('#messages').scrollTop=$('#messages').scrollHeight
 if(on&&mobile.matches)requestAnimationFrame(()=>{focusGraph($('.node.step[aria-selected="true"]')?.dataset.step||refs[phase]);revealReport()})
}
$('#switch').onclick=()=>panel(!document.body.classList.contains('selected'))
$('#expand').onclick=()=>{
 if(mobile.matches)return panel(false)
 const expanded=document.body.classList.toggle('expanded')
 $('#expand').textContent=expanded?'↙':'⤢'
}
function focusGraph(ref){
 const node=$('[data-step="'+ref+'"]')
 if(!node)return
 const box=$('.viewport'),r=node.getBoundingClientRect(),p=box.getBoundingClientRect()
 if(r.left<p.left+20||r.right>p.right-20)box.scrollLeft+=r.left-p.left-p.width*.65
}
async function graph(count,ref){
 data=position(count)
 await monitor.refresh()
 for(const node of [...document.querySelectorAll('.node.cycle')])monitor.expandCycle(node.dataset.cycle)
 await monitor.selectStep(ref)
 focusGraph(ref)
}
function controls(i){
 $('#hint').textContent=hints[i]
 $('.composerline small').textContent=i===1||i===3?'Scripted reply':'Replay control'
 $('#send').disabled=false
 $('#send').textContent=replies[i]
 $('#compare').hidden=i===0
 $('#label').textContent='Replay · No files changed'
 $('#seek').replaceChildren(...stages.map((s,j)=>{
  const b=document.createElement('button')
  b.textContent=s;b.setAttribute('aria-current',i===j?'step':'false')
  b.onclick=()=>go(j)
  return b
 }))
}
async function go(i,animate=false){
 const id=++run
 const keepGraph=i===3 && phase===2 && !$('#send').disabled
 document.body.classList.remove('replaying','expanded')
 $('#expand').textContent='⤢'
 if(!keepGraph)$('#panel').scrollTop=0
 $('#plan').hidden=i!==0
 document.body.dataset.step=i
 if(!keepGraph)monitor.setZoom(1)
 if(animate){
  panel(true)
  $('#send').disabled=true
  $('#send').textContent=['','Checking the crop…','Restoring the original…','','Checking the new layout…'][i]
  if(i===2)$('#messages').insertAdjacentHTML('beforeend',user(replies[i-1]))
  if(mobile.matches)$('#panel').scrollTop=0
  $('#messages').scrollTop=$('#messages').scrollHeight
  $('#label').textContent=$('#send').textContent
  for(let n=counts[i-1]+1;n<counts[i];n++){
    const ref=n===4?'step:C1/S4':'step:C'+(i===4?4:i+1)+'/S'+(n-counts[i-1]-(i===1?1:0))
    if(i===2&&n===10){
      document.body.classList.add('replaying')
      await graph(n,'step:C2/S5')
      focusGraph('step:C2/S2');revealReport()
      await wait(1900)
      if(id!==run)return
      document.body.classList.remove('replaying')
    }
    await graph(n,ref)
    await wait(410)
    if(id!==run)return
  }
 }
 phase=i
 if(!keepGraph)await graph(counts[i],refs[i])
 if(id!==run)return
 controls(i)
 panel(i===5)
 chat(i)
 if(keepGraph)return
 $('#panel').scrollTop=0
 revealReport()
}
$('#reset').onclick=()=>{if($('.map').dataset.orientation==='vertical')$('#orientation').click();go(0)}
$('#send').onclick=()=>{
 if(phase===0){
   panel(true)
   $('#approve').scrollIntoView({block:'nearest'})
   $('#approve').focus({preventScroll:true})
 }else if(phase===2)go(3)
 else if(phase===3){
   if($('#messages .records'))return go(4,true)
   $('#messages').innerHTML='<article>'+contextSummary()+'</article>'
   $('#hint').textContent='Session 2 found the failed crop and the restored original. Inspect either report or play the retry.'
   $('.composerline small').textContent='Replay control'
   $('#send').textContent='Play the new layout attempt'
 }else if(phase===4)go(5)
 else if(phase===5)compare(['crop','layout'])
 else go(phase+1,true)
}
async function boot(){
 setLocale('en')
 await import('../ui/companion.js')
 monitor=window.GIL_COMPANION
 await monitor.ready
 monitor.setOrientation('horizontal')
 $('.title b').textContent='GIL Monitor'
 $('.scope').insertAdjacentHTML('beforeend','<button id="orientation">View vertically</button>')
 let horizontal=true
 $('#orientation').onclick=()=>{
   horizontal=!horizontal
   monitor.setOrientation(horizontal?'horizontal':'vertical')
   $('#orientation').textContent=horizontal?'View vertically':'View horizontally'
 }
 $('.map').insertAdjacentHTML('afterend','<section class="plan-review" id="plan"><h2><span>Approval requested</span> Plan v1</h2><p class="plan-verdict">Make a square poster without losing the event details.</p><ol><li>Crop the center of the poster to 1,000 × 1,000 pixels.</li><li>Check the event name, date, time and location.</li><li>If the crop fails, preserve the evidence and wait before restoring the original.</li></ol><button id="approve">Approve plan and continue</button><small>Replay only</small></section>')
 $('#approve').onclick=()=>go(1,true)
 $('.map').addEventListener('click',e=>{
   // Selecting the verification node directly also completes the walkthrough.
   if(phase===4 && e.target.closest('[data-step="step:C2/S3"]')){
     phase=5
     document.body.dataset.step=phase
     controls(phase)
     chat(phase)
     requestAnimationFrame(()=>{focusGraph($('.node.step[aria-selected="true"]')?.dataset.step||refs[phase]);revealReport()})
     return
   }
   if(e.target.closest('.node,.cycle-report-hit'))requestAnimationFrame(()=>{
     if(!$('#plan').hidden)return
     if($('.detail').getBoundingClientRect().top>innerHeight-175)
       $('.detail').scrollIntoView({block:'start'})
   })
 })
 await go(0)
}
boot().catch(err=>{$('#messages').textContent=err.message;console.error(err)})
