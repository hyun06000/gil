import { t } from '../ui/locale.js';
// Going back after a closed failure is the model's own gil_revisit call and waits for no person
// (2026-12-11). The Monitor only reads what that move preserves and changes; it has no control and
// never writes or speaks into the chat.
export function makeRecoveryReview({app, scope, panel, document}) {
  let stopped = false, reading = false, value = null;
  const text = (tag, content) => { const e = document.createElement(tag); e.textContent = content; return e; };
  function message(content) { panel.hidden = false; panel.replaceChildren(text('h2', t('recovery.title')), text('p', content)); }
  function render() {
    if (value?.state === 'not_needed') { panel.hidden = true; panel.replaceChildren(); return; }
    message(value?.state === 'completed' ? t('recovery.completed') : value?.notice || value?.reason || t('recovery.checking'));
    if (!value?.supported) return;
    panel.append(text('p', `${value.from} → ${value.target}`));
    const list = document.createElement('ul');
    for (const change of value.changes || []) { const key = `recovery.action.${change.action}`, label = t(key); list.append(text('li', `${label === key ? change.action : label}: ${change.path}`)); }
    panel.append(list, text('p', t('recovery.archive', { archive: value.archive })));
    if (value.state !== 'completed') panel.append(text('p', t('recovery.by_model')));
  }
  return {
    async refresh() {
      if (stopped || reading) return;
      reading = true;
      try {
        const result = await app.callServerTool({name:'gil_revisit_review', arguments:{scope_id:scope}}, {timeout:10000});
        if (stopped) return;
        if (result.isError || !result.structuredContent) throw new Error(result.structuredContent?.problem || result.structuredContent?.said || t('recovery.list_failed'));
        value = result.structuredContent; render();
      } catch (e) { if (!stopped) message(e.message || t('recovery.list_failed')); }
      finally { reading = false; }
    },
    stop() { stopped = true; },
  };
}
