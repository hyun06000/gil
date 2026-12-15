import json,re,os,glob,yaml,collections,sys
D=os.path.dirname(os.path.abspath(__file__)); B=os.path.dirname(D)
CL=r'(?:Closed|닫았다): (step:C\d+/S\d+) · (\w+)'
kinds={}
def trial_kinds(run,trial):
    key=(run,trial)
    if key in kinds: return kinds[key]
    m={}
    name=trial if trial!='t1' else ''
    for d in glob.glob(f'{B}/{run}/*/pair/*/'):
        t=d.split('/')[-4][4:].replace('-codex-gil-user','').replace('ks-solver-cpp','ks').replace('react-lead-form','react').replace('vf2-speedup-networkx','vf2')
        if t!=trial: continue
        for l in open(d+'agent/gil-calls.jsonl'):
            c=json.loads(l)
            if c.get('tool')=='gil_close' and not c.get('refused'):
                x=re.search(CL,c.get('result') or '')
                if x: m[x.group(1)]=x.group(2)
    kinds[key]=m; return m
def key(s):
    m=re.match(r'step:C(\d+)/S(\d+)',s); return (int(m.group(1)),int(m.group(2))) if m else (0,0)
def parse(text):
    m=re.search(r'```(?:yaml)?\n(.*?)```',text,re.S)
    body=m.group(1).strip() if m else ''
    reason=(re.search(r'^reason:\s*(.*)$',text,re.M) or [None,''])[1]
    if body.lower() in('none',''): return {},reason,body
    try: u=yaml.safe_load(body)
    except Exception as e: return {'_error':str(e)},reason,body
    return (u if isinstance(u,dict) else {'_error':'not a mapping'}),reason,body
def sid(x): return 'memory:'+x.split(':')[-1] if not str(x).split(':')[-1].startswith('K') else 'knowledge:'+str(x).split(':')[-1]
def entries(lst):
    out=[]
    for x in lst or []:
        if isinstance(x,str): out.append((sid(x),None))
        elif isinstance(x,dict): out.append((sid(x.get('id','')),x.get('by')))
    return out
def analyse(case,arm,text):
    run,trial,step=case['id'].split('/',2); run='bench-'+run
    tk=trial_kinds(run,trial)
    pool={i['id']:i for i in case['pool']}
    u,reason,body=parse(text)
    r=dict(arm=arm,yaml=body,reason=reason,error=u.get('_error'),ops=[],problems=[])
    man=u.get('manage') or {}
    for op in('promote','confirm','demote'):
        for iid,by in entries(man.get(op)):
            r['ops'].append(dict(op=op,id=iid,by=by))
    for x in man.get('revise') or []:
        if isinstance(x,dict): r['ops'].append(dict(op='revise',id=sid(x.get('id','')),by=x.get('by'),text=x.get('text')))
    for iid,_ in entries(man.get('forget')): r['ops'].append(dict(op='forget',id=iid,by=None))
    r['new']=[dict(kind=i.get('kind'),form=i.get('form'),text=i.get('text')) for i in (u.get('new') or []) if isinstance(i,dict)]
    for o in r['ops']:
        it=pool.get(o['id'])
        tier=it['tier'] if it else None
        if it is None and o['op']!='forget': r['problems'].append(f"{o['op']} {o['id']}: not in pool")
        if o['op']=='promote' and tier=='long': r['problems'].append(f"promote {o['id']}: already long ({'refused' if arm=='new' else 'refused: promote takes only short'})")
        if o['op']=='confirm' and arm=='old': r['problems'].append('confirm does not exist in this version')
        if o['op']=='confirm' and tier!='long': r['problems'].append(f"confirm {o['id']}: not long")
        if o['by']:
            s=step if o['by']=='this' else o['by']; k=tk.get(s,'?')
            o['by_kind']=k
            if arm=='new' and k not in('verify','analysis','outcome'): r['problems'].append(f"by {s} is a {k}: not a result")
            if it and key(s)<=key(it['formed_at']): r['problems'].append(f"by {s} is not after {o['id']} formed ({it['formed_at']})")
    c=collections.Counter(o['op']+('+by' if o['by'] else '') for o in r['ops'])
    r['summary']=dict(c); r['n_new']=len(r['new'])
    return r
if __name__=='__main__':
    idx=json.load(open(D+'/cases/index.json'))
    res=[]
    for case in idx:
        row=dict(case=case['case'],id=case['id'],verdict=case['verdict'])
        for arm in('old','new'):
            p=f"{D}/cases/{case['case']}.{arm}.output.md"
            if os.path.exists(p): row[arm]=analyse(case,arm,open(p).read())
        res.append(row)
    json.dump(res,open(D+'/results.json','w'),ensure_ascii=False,indent=1)
    for r in res:
        if 'old' in r or 'new' in r:
            print(r['case'],r['id'],str(r['verdict'])[:8])
            for arm in('old','new'):
                if arm in r: print('   %s %s new=%d problems=%s'%(arm,r[arm]['summary'],r[arm]['n_new'],r[arm]['problems']))
