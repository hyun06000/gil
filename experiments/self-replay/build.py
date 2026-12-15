import json,random,collections,os,sys
D=os.path.dirname(os.path.abspath(__file__))
P=json.load(open(D+'/points.json'))
def has_long_rule(p): return any(i['tier']=='long' and i['form'] in('rule','when') and i['source'].startswith('reflected') for i in p['pool'])
random.seed(7)
pick=[]; per=collections.Counter()
quota={'failure':8,'inconclusive':4,'success':8}
pool=sorted(P,key=lambda p:(not has_long_rule(p),random.random()))
for p in pool:
    v=str(p['outcome_report'].get('verdict','')).split()[0] if p['outcome_report'].get('verdict') else ''
    v=v.strip(':,.')
    if quota.get(v,0)<=0 or per[(p['run'],p['trial'])]>=2: continue
    quota[v]-=1; per[(p['run'],p['trial'])]+=1; pick.append(p)
print(len(pick),quota)
A={arm:dict(workflow=open(f'{D}/arms/{arm}_workflow.md').read(),tool=open(f'{D}/arms/{arm}_tooldesc.txt').read(),en=json.load(open(f'{D}/arms/{arm}_en.json'))) for arm in('old','new')}
def cut(s,n=700):
    s=str(s); return s if len(s)<=n else s[:n]+' …[cut]'
def pool_lines(p,arm):
    out={'long':[],'short':[]}
    for i in p['pool']:
        mark=''
        reflected=i['source'].startswith('reflected')
        if i['tier']=='long' and (arm=='old' or reflected):
            mark=(A[arm]['en']['ctx.self_confirmed'].replace('{step}',i['confirmed'])) if i['confirmed'] else A[arm]['en']['ctx.self_unconfirmed']
        form=i['form']
        when=('when %s → '%i['when']) if i.get('when') else ''
        out[i['tier']].append('  %s %s (%s%s) %s%s'%(i['id'],form,i['source'],mark,when,i['text']))
    return out
def prompt(p,arm):
    pl=pool_lines(p,arm)
    steps='\n'.join('- %s %s\n    opened with: %s\n    closed with: %s'%(s['step'],s['kind'],cut(json.dumps(s['open'],ensure_ascii=False),400),cut(json.dumps(s['report'],ensure_ascii=False),900)) for s in p['cycle_steps'])
    ask=A[arm]['en']['receipt.self_outcome_ask'].strip()
    return f"""You are the coding agent working on the task below inside a GIL project (GIL is a tool that records your work as Steps: Define, Hypothesis, Verify, Analysis, Outcome). You are about to close an Outcome Step with gil_close. Its report is already written (below). Your only job now is the `self` argument of this same gil_close call: the update to your own Knowledge and Memory pool. Do not use any tools; answer from what is written here.

## The task, as the user gave it
{cut(p['task'],3500)}

## GIL's guidance on self
{A[arm]['workflow']}

## The `self` argument as gil_close describes it
{A[arm]['tool']}

## This Cycle since its last Outcome (the Steps you just went through)
{steps or '(none recorded)'}

## The Outcome you are closing now ({p['step']})
opened with: {cut(json.dumps(p['outcome_open'],ensure_ascii=False),500)}
report: {cut(json.dumps(p['outcome_report'],ensure_ascii=False),1500)}

## Your self pool now (as gil_context shows it)
Long-term:
{chr(10).join(pl['long']) or '  (none)'}
Short-term:
{chr(10).join(pl['short']) or '  (none)'}

## Receipt line shown when this Outcome opened
{ask}

## Answer
Reply with exactly one fenced ```yaml block holding the YAML text you would send as `self` (write the single word none inside the block if you would send no self update), then one line starting `reason:` of at most two sentences."""
os.makedirs(D+'/cases',exist_ok=True)
index=[]
for n,p in enumerate(pick,1):
    cid='c%02d'%n
    for arm in('old','new'):
        open(f'{D}/cases/{cid}.{arm}.prompt.md','w').write(prompt(p,arm))
    index.append(dict(case=cid,id=p['id'],verdict=p['outcome_report'].get('verdict'),actual_self=p['actual_self'],pool=p['pool'],cycle_kinds=[s['kind'] for s in p['cycle_steps']]))
json.dump(index,open(D+'/cases/index.json','w'),ensure_ascii=False,indent=1)
for i in index: print(i['case'],i['id'],str(i['verdict'])[:14],'long_rules=',sum(1 for x in i['pool'] if x['tier']=='long' and x['form'] in('rule','when')),'short=',sum(1 for x in i['pool'] if x['tier']=='short'),i['cycle_kinds'])
