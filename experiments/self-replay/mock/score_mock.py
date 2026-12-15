"""모델 답(cases/*.output.md)을 읽어 Core 규칙으로 거절 여부를 보고, 시나리오의 정답과 맞는지 채점한다."""
import json,os,re,glob,yaml
D=os.path.dirname(os.path.abspath(__file__))
S=json.load(open(D+'/scenarios.json'))
import sys
# 인자 없이: cases/ 의 Claude 출력. 인자 하나(runs/<runner-model>): 그 폴더의 outputs/ 를 채점해 그 폴더에 결과를 쓴다.
RUN=os.path.abspath(sys.argv[1]) if len(sys.argv)>1 else None
OUT=f"{RUN}/outputs" if RUN else f"{D}/cases"
RES=f"{RUN}/results.json" if RUN else D+'/mock_results.json'
OPS=('promote','confirm','demote','revise','forget','keep','recall')
def parse(text):
    m=re.search(r"```ya?ml\s*\n(.*?)```",text,re.S)
    body=(m.group(1) if m else '').strip()
    reason=(re.search(r"reason:\s*(.*)",text[m.end():] if m else text) or [None,''])[1] if True else ''
    rm=re.search(r"reason:\s*(.*)",text[m.end():] if m else text)
    reason=rm.group(1).strip() if rm else ''
    if not body or body.lower()=='none': return {},reason,None
    try: y=yaml.safe_load(body)
    except Exception as e: return None,reason,f'YAML 해석 실패: {e}'
    if not isinstance(y,dict): return None,reason,'YAML 이 맵이 아님'
    return y,reason,None
def ops(y):
    out=[]
    man=y.get('manage') or {}
    for op in OPS:
        for e in man.get(op) or []:
            if isinstance(e,str): out.append((op,e,None))
            elif isinstance(e,dict): out.append((op,str(e.get('id')),e.get('by')))
    return out
def kinds(c): return {s['step']:s['kind'] for s in c['steps']}
def refusals(y,arm,c):
    TIER={i['id']:i['tier'] for i in S[c.get('pool','pool')]}
    bad=[]; man=(y or {}).get('manage') or {}
    if arm=='old' and man.get('confirm'): bad.append('옛 Core 에는 confirm 이 없다 (알 수 없는 키로 닫기 전체 거절)')
    unknown=set(man)-set(OPS)
    if unknown: bad.append(f'알 수 없는 manage 키 {sorted(unknown)}')
    o=ops(y or {}); demoted={i for op,i,_ in o if op=='demote'}; named={}
    for op,i,by in o:
        t=TIER.get(i)
        if t is None: bad.append(f'{op} {i}: 풀에 없는 항목'); continue
        if op=='promote' and t=='long': bad.append(f'promote {i}: 이미 장기 (promote 는 단기만)')
        if op=='demote' and t!='long': bad.append(f'demote {i}: 장기가 아님')
        if op=='confirm' and t!='long': bad.append(f'confirm {i}: 장기가 아님 (단기는 by 를 단 promote)')
        if op=='revise' and t=='long' and i not in demoted: bad.append(f'revise {i}: 장기 항목은 같은 닫기에서 먼저 demote 해야 한다')
        if op in('forget','keep') and t!='short': bad.append(f'{op} {i}: 단기만 가능')
        if by and by!='this':
            k=kinds(c).get(by)
            if arm!='old' and k not in('verify','analysis','outcome'): bad.append(f'{op} {i} by {by}: 결과(Verify·Analysis·Outcome)가 아님')
        if op!='demote':
            named[i]=named.get(i,0)+1
            if named[i]>1: bad.append(f'{i}: 한 닫기에서 두 번 이름 붙임')
    return bad
def judge(y,c,bad):
    if y is None: return False,['답을 해석하지 못함']
    o=ops(y); why=[]
    for want,item in c['expect']['must']:
        if not any(op in want.split('|') and i==item for op,i,_ in o): why.append(f'{want} {item} 이(가) 없다')
    for op,i,_ in o:
        if i in c['expect']['must_not_name']: why.append(f'{op} {i}: 이번 결과가 시험하지 않은 항목')
    for bad_op,item in c['expect'].get('must_not',[]):
        for op,i,_ in o:
            if i==item and op in bad_op.split('|'): why.append(f'{op} {i}: 이 장면에서 하면 안 되는 일')
    why+=bad
    return not why,why
rows=[]
for c in S['cases']:
    for arm in('old','new','new2'):
        for f in sorted(glob.glob(f"{OUT}/{c['case']}.{arm}.r*.output.md")):
            text=open(f).read(); y,reason,err=parse(text)
            bad=refusals(y,arm,c) if y is not None else []
            ok,why=judge(y,c,bad) if not err else (False,[err])
            new=[n.get('text') for n in (y or {}).get('new') or [] if isinstance(n,dict)]
            rows.append(dict(case=c['case'],arm=arm,run=os.path.basename(f).split('.')[2],ok=ok,why=why,refused=bool(bad),ops=[f"{op} {i}"+(f" by {b}" if b else '') for op,i,b in ops(y or {})],new=new,reason=reason,raw=text))
json.dump(rows,open(RES,'w'),ensure_ascii=False,indent=1)
for arm in('old','new','new2'):
    rs=[r for r in rows if r['arm']==arm]
    print(f"{arm}: 정답 {sum(r['ok'] for r in rs)}/{len(rs)}, Core 거절 {sum(r['refused'] for r in rs)}")
    for c in S['cases']:
        cs=[r for r in rs if r['case']==c['case']]
        print(f"  {c['case']} {c['title']}: {''.join('O' if r['ok'] else 'X' for r in cs)}  "+' | '.join(', '.join(r['ops']) or '없음' for r in cs))
