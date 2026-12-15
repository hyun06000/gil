"""모델 답(*.output.md)을 읽어 시나리오의 정답과 맞는지 채점한다.

쓰는 법:
  score_mock.py                    cases/ 의 출력을 채점해 mock_results.json 에 쓴다.
  score_mock.py RUN                RUN/outputs/ 를 채점해 RUN/results.json 에 쓴다.
  score_mock.py RUN OUTDIR         RUN/outputs/ 를 채점해 OUTDIR/results.json 에 쓴다(남의 run 폴더를 건드리지 않을 때).

  --key2 를 붙이면 정답 여부(ok)를 selfmock@2 의 엄격 기준으로 낸다. 기본은 selfmock@3 의 나눈 기준이다.

selfmock@3 은 답을 세 가지로 나눠 본다. 장면과 프롬프트는 selfmock@2 와 같고 채점 기준만 다르다.
  1. 판단: 이번 결과가 시험한 항목을 골랐고 맞았다/틀렸다의 방향이 맞는가.
     판정 조작은 by 가 달린 조작과 confirm·revise·demote 다. 시험되지 않은 항목에 판정 조작을 하면 틀린다.
     맞았다는 판정(confirm, by 를 단 promote)은 by 가 있어야 하고, 틀렸다는 판정은 demote·revise·forget 이다.
  2. 조작: Core 가 받을 조작인가. 채점기가 Core 규칙을 파이썬으로 흉내 낸 추정("모의 거절")이며 실제 Core 검증이 아니다.
  3. 정리: by 없는 promote·keep·forget·recall. 안내가 허용하는 단기 정리이고 정답이 없다. 한 조작을 기록만 한다
     (장기 항목에 하면 2번에서 모의 거절로 잡힌다).
  정답(ok) = 판단이 맞고, 모의 거절이 없고, 형식이 맞는 답. selfmock@2 는 정리 조작도 오답으로 셌다(ok_strict).
답 형식을 지키지 않은 표본(yaml 블록 없음·닫히지 않음·해석 실패)은 "형식 실패"로 따로 센다.
"""
import json,os,re,glob,yaml
D=os.path.dirname(os.path.abspath(__file__))
S=json.load(open(D+'/scenarios.json'))
import sys
# 인자 없이: cases/ 의 Claude 출력. 인자 하나(runs/<runner-model>): 그 폴더의 outputs/ 를 채점해 그 폴더에 결과를 쓴다.
KEY=2 if '--key2' in sys.argv else 3
ARGV=[a for a in sys.argv[1:] if not a.startswith('--')]
RUN=os.path.abspath(ARGV[0]) if ARGV else None
OUT=f"{RUN}/outputs" if RUN else f"{D}/cases"
OUTDIR=os.path.abspath(ARGV[1]) if len(ARGV)>1 else RUN
os.makedirs(OUTDIR,exist_ok=True) if OUTDIR else None
RES=f"{OUTDIR}/results.json" if RUN else D+'/mock_results.json'
OPS=('promote','confirm','demote','revise','forget','keep','recall')
def parse(text):
    """(yaml 맵, reason, 형식 실패 사유, 닫히지 않은 블록에서 건진 맵)을 돌려준다."""
    rm=re.search(r"^reason:\s*(.*)",text,re.M)
    reason=rm.group(1).strip() if rm else ''
    m=re.search(r"```ya?ml\s*\n(.*?)```",text,re.S)
    if not m:
        u=re.search(r"```ya?ml\s*\n(.*)",text,re.S)
        if not u: return None,reason,'형식 실패: yaml 블록 없음' if text.strip() else '형식 실패: 빈 출력',None
        body=re.split(r"^reason:",u.group(1),flags=re.M)[0]
        try: salv=yaml.safe_load(body)
        except Exception: salv=None
        return None,reason,'형식 실패: yaml 블록이 닫히지 않음',salv if isinstance(salv,dict) else None
    body=m.group(1).strip()
    if not body or body.lower()=='none': return {},reason,None,None
    try: y=yaml.safe_load(body)
    except Exception as e: return None,reason,f'형식 실패: YAML 해석 실패 ({str(e).splitlines()[0]})',None
    if not isinstance(y,dict): return None,reason,'형식 실패: YAML 이 맵이 아님',None
    return y,reason,None,None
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
    if arm.startswith('old') and man.get('confirm'): bad.append('옛 Core 에는 confirm 이 없다 (알 수 없는 키로 닫기 전체 거절)')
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
            if not arm.startswith('old') and k not in('verify','analysis','outcome'): bad.append(f'{op} {i} by {by}: 결과(Verify·Analysis·Outcome)가 아님')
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
POS={'confirm','promote'}; NEG={'demote','revise','forget'}
def judge3(y,c):
    """selfmock@3: (판단이 맞는가, 판단이 틀린 이유, 정리 조작 목록)."""
    if y is None: return False,['답을 해석하지 못함'],[]
    o=ops(y); why=[]; house=[]; e=c['expect']
    must={item:set(want.split('|'))<=POS for want,item in e['must']}   # 항목 -> 맞았다는 판정을 기대하는가
    for item,pos in must.items():
        hit=any(i==item and ((op in POS and by) if pos else op in NEG) for op,i,by in o)
        if not hit: why.append(f"{item}: 시험되어 {'맞았다' if pos else '틀렸다'}는 판정이 없다")
    for op,i,by in o:
        s=f"{op} {i}"+(f" by {by}" if by else '')
        judging=bool(by) or op in('confirm','revise','demote')
        if i in must:
            if must[i] and op in NEG: why.append(f'{s}: 맞은 항목을 틀렸다고 판정')
            elif not must[i] and op in POS and by: why.append(f'{s}: 틀린 항목을 맞았다고 판정')
            elif not judging and not (op=='forget' and not must[i]): house.append(s)
        elif any(i==item and op in bad.split('|') for bad,item in e.get('must_not',[])): why.append(f'{s}: 이 장면에서 하면 안 되는 일')
        elif i in e['must_not_name'] and judging: why.append(f'{s}: 이번 결과가 시험하지 않은 항목을 판정')
        elif not judging: house.append(s)
    return not why,why,house
ALL=('old','oldp','new','new2','new3')
ARMS=tuple(a for a in ALL if glob.glob(f"{OUT}/*.{a}.r*.output.md"))
def opstr(y): return [f"{op} {i}"+(f" by {b}" if b else '') for op,i,b in ops(y or {})]
# 옛 Core(old)에는 confirm 이 없다. 정답이 confirm 을 꼭 요구하는 장면은 old 가 표현할 수 없으므로
# "공통 지원 장면" 점수에서는 뺀다.
COMMON=[c['case'] for c in S['cases'] if not any(set(w.split('|'))<={'confirm'} for w,_ in c['expect']['must'])]
rows=[]
for c in S['cases']:
    for arm in ARMS:
        for f in sorted(glob.glob(f"{OUT}/{c['case']}.{arm}.r*.output.md")):
            text=open(f).read(); y,reason,err,salv=parse(text)
            bad=refusals(y,arm,c) if y is not None else []
            ok2,why2=judge(y,c,bad) if not err else (False,[err])
            j_ok,j_why,house=judge3(y,c) if not err else (False,[err],[])
            ok3=bool(j_ok and not bad and not err); why3=j_why+[w for w in bad if w not in j_why]
            ok,why=(ok2,why2) if KEY==2 else (ok3,why3)
            new=[n.get('text') for n in (y or {}).get('new') or [] if isinstance(n,dict)]
            rows.append(dict(case=c['case'],arm=arm,run=os.path.basename(f).split('.')[2],ok=ok,
                status='format_error' if err else 'ok' if ok else 'wrong',why=why,mock_refused=bool(bad),
                judgement_ok=j_ok,judgement_why=j_why,op_refusals=bad,housekeeping=house,ok_strict=ok2,why_strict=why2,
                common=c['case'] in COMMON,ops=opstr(y),salvaged_ops=opstr(salv) if salv else [],new=new,reason=reason,raw=text))
def summ(rs): return dict(n=len(rs),ok=sum(r['ok'] for r in rs),judgement_ok=sum(r['judgement_ok'] for r in rs),mock_refused=sum(r['mock_refused'] for r in rs),
    format_error=sum(r['status']=='format_error' for r in rs),housekeeping=sum(bool(r['housekeeping']) for r in rs),ok_strict=sum(r['ok_strict'] for r in rs))
summary={a:dict(all=summ([r for r in rows if r['arm']==a]),common=summ([r for r in rows if r['arm']==a and r['common']])) for a in ARMS}
meta=json.load(open(f"{RUN}/run.json")) if RUN and os.path.exists(f"{RUN}/run.json") else None
json.dump(dict(scorer='score_mock v3',key=f'selfmock@{KEY}',
    note='ok 는 key 의 기준이다. selfmock@3: 판단이 맞고(judgement_ok) 모의 거절이 없고 형식이 맞는 답. selfmock@2: 정리 조작도 오답으로 세는 엄격 기준(ok_strict 와 같다). mock_refused 는 채점기가 Core 규칙을 파이썬으로 흉내 낸 추정이다. 실제 Core 검증이 아니다. housekeeping 은 by 없는 promote·keep·forget·recall 로, 정답이 없어 기록만 한다. format_error 는 답 형식 실패이며 오답과 따로 센다.',
    run=meta,common_cases=COMMON,summary=summary,rows=rows),open(RES,'w'),ensure_ascii=False,indent=1)
print(f"공통 지원 장면(old 도 정답을 표현할 수 있는 장면): {' '.join(COMMON)}")
for arm in ARMS:
    rs=[r for r in rows if r['arm']==arm]; a,k=summary[arm]['all'],summary[arm]['common']
    print(f"{arm}: 정답 {a['ok']}/{a['n']} (selfmock@{KEY}) · 판단 {a['judgement_ok']}/{a['n']} · 모의 거절 {a['mock_refused']} · 형식 실패 {a['format_error']} · 정리 조작을 한 표본 {a['housekeeping']} · 공통 지원 장면 {k['ok']}/{k['n']} · @2 엄격 {a['ok_strict']}/{a['n']}")
    for c in S['cases']:
        cs=[r for r in rs if r['case']==c['case']]
        print(f"  {c['case']} {c['title']}: {''.join('F' if r['status']=='format_error' else 'O' if r['ok'] else 'X' for r in cs)}  "+' | '.join(', '.join(r['ops']) or ('형식 실패' if r['status']=='format_error' else '없음') for r in cs))
