import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { hasSelf, axisOf, changeLine, halves, cardLines, poolModel, changedItems } from '../ui/self.mjs';
import { setLocale } from '../ui/locale.js';

setLocale('en');

const legacy = () => JSON.parse(readFileSync(new URL('../ui/fixtures/reading-one/view.json', import.meta.url)));

/** A View with a self pool: the legacy fixture plus the fields a format 12–15 project sends. */
function selfView() {
  const view = legacy();
  const steps = view.timeline.flatMap((cycle) => cycle.steps);
  steps[0].self_change = { new: ['K1', 'M1'] };
  steps[1].self_change = { promote: ['K1'], forget: ['M1'], revise: ['K2←K1'] };
  steps[1].world_snapshot_ref = 'snapshot:A2';
  view.self_pool = {
    existence_ref: 'existence:X1', journey_ref: 'journey:X1@J3',
    long: [{ id: 'K2', kind: 'knowledge', text: 'prices use two currencies', source_kind: 'world',
      source: 'snapshot:A2 notes.txt L1-L2', formed_at: steps[1].step_ref, replaces: 'K1', confirmed_by: 'unconfirmed' }],
    short: [{ id: 'M2', kind: 'when', when: 'the grader times out', text: 'time only the slow pairs',
      source_kind: 'reflection', source: `reflected @ ${steps[1].step_ref}`, formed_at: steps[1].step_ref }],
    released: 2,
    relations: [{ id: 'R1', with: 'participant:U1', description: 'the user' }],
    strand: [
      { revision: 1, step_ref: steps[0].step_ref, change: steps[0].self_change },
      { revision: 2, step_ref: steps[1].step_ref, change: steps[1].self_change },
    ],
  };
  return { view, steps };
}

test('a View without a self pool shows no self axis', () => {
  assert.equal(hasSelf(legacy()), false);
  assert.equal(poolModel(legacy()), null);
  assert.deepEqual(changedItems(legacy(), legacy().timeline[0].steps[0]), []);
});

test('the axis defaults to both and refuses names it does not know', () => {
  assert.equal(axisOf('self'), 'self');
  assert.equal(axisOf('world'), 'world');
  assert.equal(axisOf('both'), 'both');
  assert.equal(axisOf('everything'), 'both');
  assert.equal(axisOf(undefined), 'both');
});

test('a change line names what moved and leaves keep out', () => {
  assert.equal(changeLine({ new: ['K1'], keep: ['M1'] }), 'new K1');
  assert.equal(changeLine({ keep: ['M1'] }), null);
  assert.equal(changeLine({ promote: ['K1'], forget: ['M1'], revise: ['K2←K1'] }),
    'revised K2←K1 · to long-term K1 · forgot M1');
  assert.equal(changeLine(null), null);
});

test('each Step has a self half and a world half, and an empty half says no change', () => {
  const { steps } = selfView();
  assert.deepEqual(halves(steps[0]), { self: 'new K1, M1', world: null });
  assert.deepEqual(cardLines(steps[0]), ['Self: new K1, M1', 'World: no change (continues)']);
  assert.deepEqual(cardLines(steps[1])[1], 'World: new version snapshot:A2');
  assert.deepEqual(cardLines(steps[2]), ['Self: no change', 'World: no change (continues)']);
});

test('the panel lists held items by tier, counts released ones and puts the newest change first', () => {
  const { view, steps } = selfView();
  const model = poolModel(view);
  assert.equal(model.empty, false);
  assert.deepEqual(model.long.map((i) => [i.id, i.kind, i.replaces, i.confirmedBy]), [['K2', 'knowledge', 'K1', 'unconfirmed']]);
  assert.equal(model.short[0].confirmedBy, null, 'a short item carries no confirmation');
  assert.deepEqual(model.short.map((i) => [i.id, i.kind, i.when]), [['M2', 'when', 'the grader times out']]);
  assert.equal(model.released, 2);
  assert.deepEqual(model.relations.map((r) => r.with), ['participant:U1']);
  assert.deepEqual(model.strand.map((s) => [s.revision, s.step]), [[2, steps[1].step_ref], [1, steps[0].step_ref]]);
  assert.match(model.head, /journey:X1@J3/);
});

test('the detail block resolves held items and only names released ones', () => {
  const { view, steps } = selfView();
  const items = changedItems(view, steps[1]);
  assert.deepEqual(items.map((i) => [i.id, Boolean(i.released)]), [['K2', false], ['K1', true], ['M1', true]]);
});
