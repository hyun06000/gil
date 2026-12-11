import test from 'node:test';
import assert from 'node:assert/strict';
import {makeRecoveryReview} from './recovery.mjs';
// These assertions read the Korean table; the language-specific cases live in locale.test.mjs.
import { setLocale } from '../ui/locale.js';
setLocale('ko');
class Element {
  constructor(tag) { this.tag=tag; this.children=[]; this.listeners={}; this.textContent=''; this.hidden=false; }
  append(...nodes) {this.children.push(...nodes);}
  replaceChildren(...nodes) {this.children=nodes;}
  addEventListener(name,fn) {this.listeners[name]=fn;}
  querySelectorAll(tag) {return this.children.flatMap(n=>[...(n.tag===tag?[n]:[]),...n.querySelectorAll(tag)]);}
  allText() {return this.textContent+this.children.map(n=>n.allText()).join(' ');}
}
// Since 2026-12-11 the model goes back with gil_revisit and no person approves it, so the Monitor only shows
// what going back will preserve and change. It never calls a write tool and never speaks into the chat.
function rig() {
  const panel=new Element('section'), calls=[], messages=[], doc={createElement:tag=>new Element(tag)};
  const state={value:{supported:true,state:'ready',from:'cycle:C2',target:'cycle:C1',digest:'digest',archive:'.gil/revisit-preserved/test',
    changes:[{path:'<img onerror=attack>.md',action:'preserve'},{path:'report.md',action:'replace'}]},failRead:false};
  const app={async callServerTool(call) {
    calls.push(call);
    if(call.name!=='gil_revisit_review') throw new Error(`unexpected tool ${call.name}`);
    if(state.failRead) return {isError:true,structuredContent:{problem:'protected path differs'}};
    return {structuredContent:state.value,_meta:{'gil/revisitApprovalToken':'private'}};
  }, async sendMessage(message) { messages.push(message); return {}; }};
  const review=makeRecoveryReview({app,scope:'scope1',panel,document:doc});
  return {review,panel,calls,messages,state};
}
test('a ready revisit is shown read-only: the changes, the preserved place and who goes back, with no button',async()=>{
  const r=rig();await r.review.refresh();
  assert.deepEqual(r.calls.map(c=>c.name),['gil_revisit_review']);
  assert.equal(r.panel.querySelectorAll('button').length,0);
  const said=r.panel.allText();
  assert.match(said,/cycle:C2 → cycle:C1/);assert.match(said,/report\.md/);assert.match(said,/revisit-preserved\/test/);
  assert.match(said,/gil_revisit/);assert.match(said,/승인을 기다리지 않습니다/);
  assert.doesNotMatch(said,/승인 전에는/);
  assert.match(said,/<img onerror=attack>/);assert.equal(r.panel.querySelectorAll('img').length,0);
  assert.ok(!said.includes('private'));
  assert.equal(r.messages.length,0);
});
test('every state reads only: resumable and completed show no control and send nothing to the chat',async()=>{
  for (const state of ['resumable','completed']) {
    const r=rig();r.state.value={...r.state.value,state};await r.review.refresh();await r.review.refresh();
    assert.equal(r.panel.querySelectorAll('button').length,0,state);
    assert.ok(r.calls.every(c=>c.name==='gil_revisit_review'),state);
    assert.equal(r.messages.length,0,state);
    if (state==='completed') assert.match(r.panel.allText(),/복원을 마쳤습니다/);
  }
});
test('not needed hides the panel; a failed read shows the problem; unsupported shows the reason',async()=>{
  const r=rig();r.state.value={supported:true,state:'not_needed'};await r.review.refresh();
  assert.equal(r.panel.hidden,true);assert.equal(r.panel.children.length,0);
  r.state.failRead=true;await r.review.refresh();
  assert.equal(r.panel.hidden,false);assert.match(r.panel.allText(),/protected path differs/);
  r.state.failRead=false;r.state.value={supported:false,reason:'이 플랫폼은 아직 제공하지 않는다'};await r.review.refresh();
  assert.match(r.panel.allText(),/아직 제공하지 않는다/);assert.equal(r.panel.querySelectorAll('button').length,0);
});
test('a stopped panel reads nothing more',async()=>{
  const r=rig();r.review.stop();await r.review.refresh();
  assert.equal(r.calls.length,0);
});
