// Check scripts write gil_open contracts and gil_close Reports as Report text, the form the Core keeps.
// The MCP wire takes them as objects of string fields (src/mcp/body.rs), so the scripts translate here,
// in one place — the JavaScript twin of tests/body_shim.rs, with the same fixture defaults for the
// fields an exploration Chain asks for. A text that is not a Report is sent as it stands: the wire then
// refuses it as a string, which is what an agent sending such a text would meet.

const NAME = /^([A-Za-z0-9_.]+):(?: (.*))?$/;

/** `name: value` lines, `name: |` followed by indented lines. `null` when the text is not a Report. */
export function parseReport(text) {
  if (typeof text !== 'string') return null;
  const fields = {};
  const lines = text.replace(/\r\n/g, '\n').split('\n');
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.trim() === '') continue;
    const match = NAME.exec(line);
    if (!match) return null;
    const [, name, value = ''] = match;
    if (Object.hasOwn(fields, name)) return null;
    if (value === '|') {
      const block = [];
      while (i + 1 < lines.length && (lines[i + 1].startsWith('  ') || lines[i + 1] === '')) block.push(lines[++i].slice(2));
      while (block.length && block.at(-1) === '') block.pop();
      fields[name] = block.join('\n');
    } else fields[name] = value.trim();
  }
  return Object.keys(fields).length ? fields : null;
}

function withDefaults(fields) {
  for (const answer of ['problem_solved', 'success_condition_met']) {
    if (fields[answer] === 'yes') fields[answer] = true;
    else if (fields[answer] === 'no') fields[answer] = false;
  }
  const add = (name, value) => { if (!Object.hasOwn(fields, name)) fields[name] = value; };
  if ('execution' in fields && 'evidence_files' in fields) { add('command', "the fixture's write"); add('observed', "the fixture's file"); }
  if ('interpretation' in fields && !('hypothesis_fit' in fields) && !('evidence.verify_ref' in fields)) {
    add('untried', 'none'); add('why_nothing_more', 'a fixture has nothing more to try');
    add('whole_check', Array.from({length: 60}, (_, n) => `cycle:C${n + 1}`).join(' '));
    add('outside_record', 'none');
    add('major_problems', "M1: the fixture's result — judged by the fixture's check");
    add('anti_goals', 'none in a fixture'); add('edge_cases', 'none in a fixture');
    add('hardest', 'nothing in a fixture'); add('not_observable_here', 'none');
  }
  if ('hypothesis' in fields) add('change', "write the fixture's files");
  if (fields.verdict === 'failure' && 'lesson' in fields && !('outcome_ref' in fields)) add('changed', "the fixture's files");
  if ('outcome_ref' in fields || 'closing_synthesis_ref' in fields) { add('analysis', "the fixture's result"); add('reflection', 'nothing to change in a fixture'); }
  if ('closing_synthesis_ref' in fields) { add('next_direction.action', 'end'); add('next_direction.reason', 'the fixture ends here'); }
  if ('problem_solved' in fields) { add('unverified', 'none'); add('against_item', 'same'); }
  return fields;
}

/** The arguments of one tool call with its text body, if any, as the object the wire takes. */
export function wireArguments(name, args) {
  if (name === 'gil_plan_propose' && Array.isArray(args?.draft?.items)) {
    // Fixtures name an item's deciding observation `done_when`, as the record stores it.
    const items = args.draft.items.map(item => {
      if (!item || typeof item !== 'object' || !Object.hasOwn(item, 'done_when')) return item;
      const {done_when, ...rest} = item;
      return {source: 'the synthetic request of this check', command: 'cat evidence/result.md', part_of: 'M1', ...rest, observation: done_when};
    });
    return {...args, draft: {...args.draft, items}};
  }
  const field = name === 'gil_open' ? 'contract' : name === 'gil_close' ? 'report' : null;
  if (!field || !args || typeof args[field] !== 'string') return args;
  const fields = parseReport(args[field]);
  return fields ? {...args, [field]: withDefaults(fields)} : args;
}
