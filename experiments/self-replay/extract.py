import os,json,glob,sys,re,yaml,collections
CL=r'(?:Closed|닫았다): (step:C\d+/S\d+) · (\w+)'
def short(n): return (n.replace('-codex-gil-user','').replace('ks-solver-cpp','ks').replace('react-lead-form','react').replace('vf2-speedup-networkx','vf2'))
def sid(x): return (x if isinstance(x,str) else str(x.get('id',''))).split(':')[-1]
def srcstr(src,here):
    if 'path' in src: return ('%s %s %s'%(src.get('snapshot','snapshot:now'),src['path'],src.get('at',''))).strip()
    if 'relation' in src: return '%s @ %s'%(src['relation'],here if src.get('said_in')=='this' else src.get('said_in'))
    if 'reflected_in' in src: return 'reflected @ %s'%(here if src['reflected_in']=='this' else src['reflected_in'])
    return '?'
out=[]
for run in sys.argv[2:]:
  for d in sorted(glob.glob(run+'/*/pair/*/')):
    trial=short(d.split('/')[-4][4:]) or 't1'
    if not os.path.exists(d+'agent/gil-calls.jsonl'): continue
    calls=[json.loads(l) for l in open(d+'agent/gil-calls.jsonl')]
    sess=glob.glob(d+'agent/sessions/**/*.jsonl',recursive=True)
    task=''
    if sess:
        for l in open(sess[0]):
            r=json.loads(l); pl=r.get('payload') or {}
            if pl.get('type')=='message' and pl.get('role')=='user':
                t=' '.join(x.get('text','') for x in pl.get('content') or [] if isinstance(x,dict))
                if not t.startswith('<environment'): task=t; break
    items={}; nm=nk=1; steps=[]; pending_open={}
    for c in calls:
        a=c.get('arguments') or {}
        if c.get('tool')=='gil_open' and not c.get('refused'):
            pending_open={k:v for k,v in a.items() if k not in('project_root',)}
        if c.get('tool')!='gil_close' or c.get('refused'): continue
        m=re.search(CL,c.get('result') or '')
        if not m: continue
        step,kind=m.groups(); rep=a.get('report') or {}
        s=a.get('self'); u=None
        try: u=yaml.safe_load(s) if isinstance(s,str) and s.strip() else (s if isinstance(s,dict) else None)
        except Exception: u=None
        # decision point: outcome close with a reflected rule/when held
        if kind=='outcome' and any(i['form'] in('rule','when') and i['tier'] in('short','long') for i in items.values()):
            cyc=step.split('/')[0]
            cyc_steps=[x for x in steps if x['step'].split('/')[0]==cyc]
            # since the last outcome in this cycle
            idx=max([i for i,x in enumerate(cyc_steps) if x['kind']=='outcome'],default=-1)
            out.append(dict(id='%s/%s/%s'%(run.split('/')[-1].replace('bench-',''),trial,step),run=run.split('/')[-1],trial=trial,step=step,
                task=task, pool=[dict(id=('knowledge:' if k.startswith('K') else 'memory:')+k,**{kk:vv for kk,vv in v.items()}) for k,v in items.items() if v['tier'] in('short','long')],
                cycle_steps=cyc_steps[idx+1:], outcome_open=pending_open, outcome_report=rep, actual_self=s))
        steps.append(dict(step=step,kind=kind,open=pending_open,report=rep))
        if not isinstance(u,dict): continue
        for it in u.get('new') or []:
            if it.get('kind')=='knowledge': k='K%d'%nk; nk+=1
            else: k='M%d'%nm; nm+=1
            items[k]=dict(form=it.get('form') or 'knowledge',when=it.get('when'),text=it.get('text'),source=srcstr(it.get('source') or {},step),formed_at=step,tier='long' if it.get('promote') else 'short',confirmed=None)
        man=u.get('manage') or {}
        for x in man.get('promote') or []:
            k=sid(x)
            if k in items: items[k]['tier']='long'; items[k]['confirmed']=(step if x.get('by')=='this' else x.get('by')) if isinstance(x,dict) and x.get('by') else None
        for x in man.get('confirm') or []:
            k=sid(x)
            if k in items: items[k]['confirmed']=step if x.get('by')=='this' else x.get('by')
        for x in man.get('demote') or []:
            k=sid(x)
            if k in items: items[k]['tier']='short'; items[k]['confirmed']=None
        for x in man.get('forget') or []:
            k=sid(x)
            if k in items: items[k]['tier']='forgotten'
        for x in man.get('revise') or []:
            k=sid(x)
            if k in items:
                items[k]['tier']='replaced'; nk2=('K%d'%nk) if k.startswith('K') else ('M%d'%nm)
                if k.startswith('K'): nk+=1
                else: nm+=1
                items[nk2]=dict(items[k]); items[nk2].update(text=x.get('text'),formed_at=step,tier='short',confirmed=None)
json.dump(out,open(sys.argv[1],'w'),ensure_ascii=False,indent=1)
c=collections.Counter((o['run'],o['trial']) for o in out)
print(len(out)); [print(k,v) for k,v in sorted(c.items())]
print(collections.Counter(str(o['outcome_report'].get('verdict'))[:12] for o in out))
