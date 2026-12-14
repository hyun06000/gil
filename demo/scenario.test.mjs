import test from 'node:test'
import assert from 'node:assert/strict'
import {snapshot} from './scenario.mjs'
import {place} from '../ui/layout.js'
test('replay preserves the failed branch and its evidence',()=>{
 const first=snapshot(0)
 for(let i=0;i<4;i++){
   const {view,details}=snapshot(i)
   const plan=place(view,new Set(),'horizontal')
   assert.equal(plan.nodes.length,[9,14,19,19][i])
   assert.deepEqual(plan.nodes.map(n=>n.ref),Object.keys(details))
   assert.deepEqual(details['step:C2/S3'],first.details['step:C2/S3'])
   const returns=plan.edges.filter(e=>e.kind==='revisit')
   assert.equal(returns.length,i?1:0)
   if(i){
     assert.equal(returns[0].from.ref,'step:C2/S5')
     assert.equal(returns[0].to.ref,'step:C1/S4')
   }
 }
})

import {position} from './scenario.mjs'
test('plan, failure, recovery and retry expose only their own history',()=>{
 for(let count=3;count<=19;count++){
  const {view,details}=position(count)
  const graph=place(view,new Set(),'horizontal')
  assert.equal(graph.nodes.length,count)
  assert.deepEqual(graph.nodes.map(n=>n.ref),Object.keys(details))
  assert.equal(graph.edges.some(e=>e.kind==='revisit'),count>=10)
 }
 assert.equal(position(3).details['step:C1/S3'].report,null)
 assert.equal(position(9).view.timeline.at(-1).report.verdict,'failure')
 assert.equal(position(14).view.timeline.at(-1).revisit_from_cycle_ref,'cycle:C2')
 assert.equal(position(19).view.timeline.at(-1).report.verdict,'success')
})

test('the completed replay retains both verification reports for comparison',()=>{
 const result=position(19)
 const crop=result.details['step:C2/S3']
 assert.deepEqual(crop,position(9).details['step:C2/S3'])
 assert.match(crop.report.fields[0].value,/None of the four/)
 assert.match(result.details['step:C4/S3'].report.fields[0].value,/all readable/)
 assert.equal(result.view.current.cycle_ref,'cycle:C4')
 for(const cycle of ['cycle:C2','cycle:C4']){
   const verification=result.view.timeline.find(c=>c.cycle_ref===cycle).steps[2]
   assert.deepEqual(verification.visuals,{state:'attached',count:1})
 }
})
