// English editorial reconstruction of the rehearsal. No raw project records or host calls.
const attempts=[
 ['Plan','success',[
  'Can we make a square poster without losing any event details?',
  'Keep the waveform and all four details readable. Leave the small print in place if it fits.',
  'Try a center crop. If it fails, restore the original before changing the layout.',
  'The user approved the plan. Keep the original SVG intact.']],
 ['Center crop','failure',[
  'Can the middle 1,000 pixels hold the full event listing?',
  'The artwork is centered, but the typography sits near the outer edges.',
  'The crop kept the artwork. None of the four event details are readable.',
  'Both text blocks extend beyond the crop. Enlarging the result cannot recover them.',
  'The crop failed. Return to the approved starting point and keep the evidence.']],
 ['Recovery','success',[
  'Did Revisit restore the exact original PNG?',
  'The recovered file should have the same SHA-256 digest as the original.',
  'The restored PNG matches the original. The failed crop is still attached to its earlier step.',
  'Both files are 2,000 × 1,000 pixels and have the same SHA-256 digest.',
  'The original is back. Use the editable artwork for the next attempt.']],
 ['New layout','success',[
  'Can a different arrangement keep all four details readable?',
  'Move the title above the waveform and place the schedule and location below it.',
  'NIGHT WAVES FESTIVAL, 12.24, 19:00 and SEOUL are all readable.',
  'The layout keeps the small print and passes all four checks, even at 500 pixels wide.',
  'The user chose this version. The original failure and both verification results remain available.']]
]
export const labels=attempts.map(a=>a[0])
export function snapshot(phase){
 const details={}
 const timeline=attempts.slice(0,Math.min(phase+2,4)).map(([label,verdict,notes],i)=>{
  const cycle_ref='cycle:C'+(i+1)
  const kinds=i?['define','hypothesis','verify','analysis','outcome']:['question','interpretation','synthesis','outcome']
  const steps=kinds.map((kind,j)=>{
   const step_ref='step:C'+(i+1)+'/S'+(j+1)
   const fields=[{name:label,value:notes[j]}]
   if(i===2&&kind==='verify')fields.push({name:'Recorded SHA-256',value:'2bae7fbda616c87c5a9fa8569e73962963716559829bfc469c0096da5857c45e'})
   details[step_ref]={schema_version:1,cycle_ref,step_ref,kind,state:'closed',report:{fields}}
   return {step_ref,kind,state:'closed',summary:notes[j]}
  })
  return {cycle_ref,kind:i?'experiment':'interview',state:'closed',steps,
   parent_cycle_ref:[null,'cycle:C1','cycle:C1','cycle:C3'][i],
   revisit_from_cycle_ref:i===2?'cycle:C2':null,
   relation_to_current:i===1&&phase?'revisit_source':'active_path',
   experiment_definition:i?{problem:notes[0],success_condition:i===2?'The restored PNG must match the original SHA-256.':'The name, date, time and location must be readable.'}:null,
   interview_question:i?null:{question:notes[0],response:notes[1],state:'asked'},
   report:{verdict,handoff_summary:notes.at(-1),outcome_lesson:notes.at(-1),
    next_direction:{action:i===1?'revisit':'open_child',target_cycle_ref:i===1?'cycle:C1':null,reason:notes.at(-1)}}}
 })
 const last=timeline.at(-1)
 return {details,view:{schema_version:1,captured_at_unix_ms:0,timeline,
  current:{cycle_ref:last.cycle_ref,step_ref:null,existence_ref:'existence:X1',journey_ref:['journey:X1@J9','journey:X1@J14','journey:X1@J19','journey:X1@J19'][phase]},
  current_will:null,next_actions:[],world:{state:'clean',reason:null,baseline_snapshot_ref:'snapshot:A'+Math.min(phase+2,4),verify_can_confirm:false}}}
}

// Only expose the nodes visible at this point in the replay.
export function position(count){
 const phase=count<=9?0:count<=14?1:2
 const {view,details}=snapshot(phase)
 const visible=new Set()
 for(const cycle of view.timeline){
   cycle.steps=cycle.steps.filter(s=>{
     if(visible.size>=count)return false
     visible.add(s.step_ref)
     if(cycle.kind==='experiment'&&['verify','analysis'].includes(s.kind))
       s.visuals={state:s.kind==='verify'?'attached':'references',count:1}
     return true
   })
 }
 view.timeline=view.timeline.filter(c=>c.steps.length)
 const last=view.timeline.at(-1)
 const step=last.steps.at(-1)
 const pending=step.kind!=='outcome'
 if(pending){
   last.state='open'
   last.report=null
   if(count===3){
     step.state=details[step.step_ref].state='open'
     step.summary=null
     details[step.step_ref].report=null
   }
 }
 if(count===3){
   view.current_will={objective:'Approve a plan for the square poster',next_action:'Review the proposed plan.',done_when:'The user approves the plan.',target_step_ref:step.step_ref}
 }
 view.current.cycle_ref=last.cycle_ref
 view.current.step_ref=pending?step.step_ref:null
 view.current.journey_ref='journey:X1@J'+(count===3?2:count)
 view.world.baseline_snapshot_ref='snapshot:A'+(count<7?1:count<=9?2:count<12?1:count<17?3:4)
 return {view,details:Object.fromEntries(Object.entries(details).filter(([ref])=>visible.has(ref)))}
}

// Session 2 reads the recorded verification reports, never the prior chat.
export function handoff(details){
 return ['step:C2/S3','step:C3/S3'].map(ref=>{
   const field=details[ref].report.fields[0]
   return {ref,title:field.name,summary:field.value}
 })
}
