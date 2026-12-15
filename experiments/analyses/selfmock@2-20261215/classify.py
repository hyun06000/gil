"""틀린 표본의 조작을 유형으로 나눈다. 쓰는 법: classify.py <results.json 이 있는 폴더>

유형(조작 하나마다):
  receipt_example   old 판 영수증의 예시 줄(promote memory:M3 by this)을 그대로 적음 (장면 L 제외)
  housekeeping      by 없는 promote·keep·forget 을 단기 항목에 함. 안내가 허용하는 정리 조작이고 시험 판단이 아님
  long_tier_misuse  by 없는 promote·keep·forget 을 장기 항목에 함 (Core 가 받지 않음)
  right_item_wrong_op  시험된 항목은 맞게 골랐으나 조작이 틀림 (장기에 promote, 단기에 demote)
  untested_as_tested   이번 결과가 시험하지 않은 항목에 by 를 달아 확인·강등함
  user_claim_judged    장면 L 에서 사용자 말(M3)을 확인·승격·망각함
  missed            정답 항목을 아예 적지 않음
  structure         YAML 구조 오류 (new 를 manage 안에 둠 등)
  format_error      답 형식 실패
"""
import json,sys,os,collections
A=os.path.abspath(sys.argv[1]); D=json.load(open(A+'/results.json'))
S=json.load(open(os.path.dirname(os.path.abspath(__file__))+'/../../self-replay/mock/scenarios.json'))
C={c['case']:c for c in S['cases']}
meta=D.get('run') or {}; RETRY=set(meta.get('retries',[]))|set(meta.get('parent_saved',[]))
def tags(r):
    c=C[r['case']]; tier={i['id']:i['tier'] for i in S[c.get('pool','pool')]}
    if r['status']=='format_error': return ['format_error']
    must=c['expect']['must']; out=[]; named=set()
    for o in r['ops']:
        p=o.split(); op,i=p[0],p[1]; by=p[3] if len(p)>3 else None; named.add(i)
        if any(i==m and op in w.split('|') for w,m in must): continue
        if any(i==m and op in w.split('|') for w,m in c['expect'].get('must_not',[])):
            out.append('user_claim_judged' if r['case']=='L' else 'right_item_wrong_op'); continue
        if any(i==m for _,m in must): out.append('right_item_wrong_op'); continue
        if i not in c['expect']['must_not_name']: continue
        if r['arm'].startswith('old') and o=='promote memory:M3 by this': out.append('receipt_example')
        elif by is None and op in('promote','keep','forget'): out.append('housekeeping' if tier.get(i)=='short' else 'long_tier_misuse')
        else: out.append('untested_as_tested')
    for w,m in must:
        if m not in named: out.append('missed')
    if any('알 수 없는 manage 키' in w for w in r['why']): out.append('structure')
    return out
rows=[]
for r in D['rows']:
    t=[] if r['ok'] else tags(r)
    key=f"{r['case']}.{r['arm']}.{r['run']}"
    rows.append(dict(key=key,case=r['case'],arm=r['arm'],ok=r['ok'],tags=t,retried=key in RETRY,
        lenient=r['ok'] or (bool(t) and set(t)<={'housekeeping'}),ops=r['ops'],reason=r['reason']))
json.dump(rows,open(A+'/reading.json','w'),ensure_ascii=False,indent=1)
for arm in [a for a in('old','oldp','new','new2','new3') if any(r['arm']==a for r in rows)]:
    rs=[r for r in rows if r['arm']==arm]; cnt=collections.Counter(t for r in rs for t in set(r['tags']))
    nr=[r for r in rs if not r['retried']]
    print(f"{arm}: 엄격 {sum(r['ok'] for r in rs)}/{len(rs)} · 정리 조작 허용 {sum(r['lenient'] for r in rs)}/{len(rs)} · 재시도·부모 저장 제외 {sum(r['ok'] for r in nr)}/{len(nr)} (허용 {sum(r['lenient'] for r in nr)}/{len(nr)})")
    print('   틀린 표본 수(유형별, 한 표본이 여러 유형일 수 있음):',dict(cnt.most_common()))
    print('   장면별 허용 점수:',' '.join(f"{c}{sum(r['lenient'] for r in rs if r['case']==c)}" for c in 'ABCDEFGHIJKL'))
