import test from 'node:test';
import assert from 'node:assert/strict';
import {cycleReportDetail} from '../ui/cycle-report.js';
// These assertions read the Korean table; the language-specific cases live in locale.test.mjs.
import { setLocale } from '../ui/locale.js';
setLocale('ko');
test('cycle projection preserves identity, literal text and source without mutation',()=>{
  const c={cycle_ref:'cycle:C3',kind:'experiment',state:'closed',report:{verdict:'success',handoff_summary:'<img src=x onerror=alert(1)>',outcome_lesson:'stored lesson',next_direction:{action:'open_child',reason:'next',target_cycle_ref:null}}};
  const before=structuredClone(c),d=cycleReportDetail(c);
  assert.deepEqual(d.owner,{kind:'cycle',ref:'cycle:C3'});
  assert.equal(d.step_ref,undefined);
  assert.equal(d.report.fields[0].value,'성공 (success)','verdict keeps the stored value beside the word');
  assert.equal(cycleReportDetail({...c,report:{...c.report,verdict:'failure'}}).report.fields[0].value,'성공 미확인 (failure)');
  assert.equal(cycleReportDetail({...c,report:{...c.report,verdict:'inconclusive'}}).report.fields[0].value,'판단 불가 (inconclusive)');
  assert.equal(cycleReportDetail({...c,report:{...c.report,verdict:'odd'}}).report.fields[0].value,'odd','unknown values are shown as stored');
  assert.equal(d.report.fields[1].value,c.report.handoff_summary);
  assert.equal(d.report.fields[2].name,'판정의 교훈 (Outcome)');
  assert.equal(d.report.fields.length,5);assert.deepEqual(c,before);
});
test('open cycle has no invented report or optional fields',()=>{
  assert.equal(cycleReportDetail({cycle_ref:'cycle:C1',kind:'interview',state:'open',report:null}).report,null);
  assert.equal(cycleReportDetail({cycle_ref:'cycle:C1',kind:'interview',state:'closed',report:{verdict:'success',handoff_summary:'handoff'}}).report.fields.length,2);
});
