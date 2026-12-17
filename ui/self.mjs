// The self axis of the Monitor (formats 12–15). Pure words and shapes over the View's `self_pool` and
// each Step's `self_change` / `world_snapshot_ref`; the DOM lives in companion.js.
//
// Nothing here judges. A Step's self half is what its close recorded; its world half is the Snapshot a
// closed Verify recorded. A Step that recorded neither says so — it is never filled in.
import { t } from './locale.js';

/** The three ways to look at the graph. `both` is the default (spec §8, decision 9). */
export const AXES = ['both', 'self', 'world'];

/** Whether this View carries the self axis at all. */
export function hasSelf(view) {
  return Boolean(view && view.self_pool && typeof view.self_pool === 'object');
}

/** An axis name the Monitor knows; anything else is the default. */
export function axisOf(value) {
  return AXES.includes(value) ? value : 'both';
}

const CHANGE_ORDER = ['new', 'revise', 'promote', 'demote', 'forget', 'recall'];

/** "new K1 · long-term M2" for one close's change, or null when it changed nothing shown.
 *  `keep` is not listed: it says a short item stays short, which is no change to see. */
export function changeLine(change) {
  if (!change || typeof change !== 'object') return null;
  const parts = [];
  for (const key of CHANGE_ORDER) {
    const ids = Array.isArray(change[key]) ? change[key] : [];
    if (ids.length) parts.push(t(`self.change_${key}`, { ids: ids.join(', ') }));
  }
  return parts.length ? parts.join(' · ') : null;
}

/** The two halves of one Step node: what the close did to the self, and whether the world moved. */
export function halves(step) {
  const self = changeLine(step && step.self_change);
  const world = step && typeof step.world_snapshot_ref === 'string' ? step.world_snapshot_ref : null;
  return { self, world };
}

/** Card lines for a Step on a self project, in the order the node draws them: self above, world below. */
export function cardLines(step) {
  const { self, world } = halves(step);
  return [
    self ? t('self.card_self', { what: self }) : t('self.card_self_none'),
    world ? t('self.card_world', { snapshot: world }) : t('self.card_world_none'),
  ];
}

/** A short aria addition for a Step node. */
export function nodeLabel(step) {
  const { self, world } = halves(step);
  const out = [];
  if (self) out.push(t('self.card_self', { what: self }));
  if (world) out.push(t('self.card_world', { snapshot: world }));
  return out.join(' · ');
}

/** One held item as the panel lists it. */
export function itemModel(item) {
  return {
    id: item.id,
    kind: t(`self.kind_${['knowledge', 'claim', 'rule', 'when'].includes(item.kind) ? item.kind : 'knowledge'}`),
    when: item.when || null,
    text: item.text,
    source: item.source,
    sourceKind: item.source_kind,
    formedAt: item.formed_at,
    replaces: item.replaces || null,
    confirmedBy: typeof item.confirmed_by === 'string' ? item.confirmed_by : null,
  };
}

/** The panel: long and short items, relations, the released count, and the strand newest first. */
export function poolModel(view) {
  if (!hasSelf(view)) return null;
  const pool = view.self_pool;
  const list = (items) => (Array.isArray(items) ? items : []).map(itemModel);
  const strand = (Array.isArray(pool.strand) ? pool.strand : [])
    .map((one) => ({ revision: one.revision, step: one.step_ref, line: changeLine(one.change) || t('self.change_keep_only') }))
    .reverse();
  const long = list(pool.long);
  const short = list(pool.short);
  const relations = (Array.isArray(pool.relations) ? pool.relations : [])
    .map((r) => ({ id: r.id, with: r.with, description: r.description }));
  return {
    head: t('self.title', { journey: pool.journey_ref }),
    long, short, relations, strand,
    released: Number.isInteger(pool.released) ? pool.released : 0,
    empty: long.length === 0 && short.length === 0,
  };
}

/** Where a Step's self change names items, the items as the pool holds them now (released ones are
 *  only named). Used by the detail panel. */
export function changedItems(view, step) {
  if (!hasSelf(view) || !step || !step.self_change) return [];
  const pool = view.self_pool;
  const held = new Map([...(pool.long || []), ...(pool.short || [])].map((item) => [item.id, item]));
  const ids = [];
  for (const key of CHANGE_ORDER) {
    for (const entry of step.self_change[key] || []) {
      const id = key === 'revise' ? String(entry).split('←')[0] : entry;
      if (!ids.includes(id)) ids.push(id);
    }
  }
  return ids.map((id) => held.has(id) ? itemModel(held.get(id)) : { id, released: true });
}
