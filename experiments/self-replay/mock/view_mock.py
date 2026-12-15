"""mock_results.json 을 읽어 한국어 뷰어 mock.html 을 만든다."""
import json,os,html,difflib
D=os.path.dirname(os.path.abspath(__file__))
S=json.load(open(D+'/scenarios.json')); import sys
RUN=os.path.abspath(sys.argv[1]) if len(sys.argv)>1 else None
R=json.load(open(f"{RUN}/results.json" if RUN else D+'/mock_results.json'))
e=lambda s:html.escape(str(s or ''))
ARMS=[a for a in('old','new','new2') if any(r['arm']==a for r in R)]
LABEL={'old':'고치기 전 (12f2dd2)','new':'1차 보완 (confirm·결과만 by)','new2':'2차 보완 (따른 것 ≠ 시험, when 규칙)'}
def want(c):
    m=c['expect']['must']; n=c['expect'].get('must_not',[])
    s=', '.join(f"{w.replace('|',' 또는 ')} {i}" for w,i in m) if m else '시험된 기존 항목 없음 (새 항목은 괜찮음)'
    return s+(''.join(f" · 하면 안 됨: {w.replace('|',' 또는 ')} {i}" for w,i in n))
po=open(f"{D}/cases/A.old.prompt.md").read().splitlines(); pn=open(f"{D}/cases/A.new.prompt.md").read().splitlines()
diff=[l for l in difflib.unified_diff(po,pn,'고치기 전','고친 뒤',n=0,lineterm='') if not l.startswith('@@')]
def dline(l): 
    cls='add' if l.startswith('+') and not l.startswith('+++') else 'del' if l.startswith('-') and not l.startswith('---') else ''
    return f'<div class="{cls}">{e(l)}</div>'
tot={a:(sum(r['ok'] for r in R if r['arm']==a),sum(1 for r in R if r['arm']==a),sum(r['refused'] for r in R if r['arm']==a)) for a in ARMS}
grid=''
for c in S['cases']:
    cells=''
    for a in ARMS:
        rs=[r for r in R if r['case']==c['case'] and r['arm']==a]
        cells+='<td>'+''.join(f'<span class="{"ok" if r["ok"] else "no"}">{"O" if r["ok"] else "X"}</span>' for r in rs)+'</td>'
    grid+=f'<tr><td><a href="#{c["case"]}">{c["case"]}</a></td><td>{e(c["title"])}</td><td>{e(want(c))}</td>{cells}</tr>'
sec=''
def pool_text(c): return '\n'.join(f"{i['id']}  [{'장기' if i['tier']=='long' else '단기'}] {i['form']} — {i['text']}  (출처: {i['source']})" for i in S[c.get('pool','pool')])
for c in S['cases']:
    steps='\n'.join(f"{s['step']} {s['kind']}: {s['report']}" for s in c['steps'])
    cols=''
    for a in ARMS:
        rs=[r for r in R if r['case']==c['case'] and r['arm']==a]
        runs=''.join(f'''<div class="run {'okb' if r['ok'] else 'nob'}"><b>{r['run']} — {'정답' if r['ok'] else '오답'}</b>
<div class=sm>모델이 한 일: {e(', '.join(r['ops']) or 'manage 없음')}{(' · 새 항목: '+e(' / '.join(map(str,r['new'])))) if r['new'] else ''}</div>
{''.join(f'<div class="sm bad">✗ {e(w)}</div>' for w in r['why'])}
<details><summary>모델 답 원문</summary><pre>{e(r['raw'])}</pre></details></div>''' for r in rs)
        pr=open(f"{D}/cases/{c['case']}.{a}.prompt.md").read()
        cols+=f'''<div class=pane><h4>{LABEL[a]}</h4>{runs}
<details><summary>모델에 들어간 입력 전문 ({len(pr):,}자)</summary><pre class=in>{e(pr)}</pre></details></div>'''
    sec+=f'''<section id="{c['case']}"><h3>{c['case']}. {e(c['title'])} <span class=v>Outcome {c['outcome_step']} · {e(c['outcome_report']['verdict'])}</span></h3>
<details><summary>이 장면의 자아 풀</summary><pre class=sc>{e(pool_text(c))}</pre></details><pre class=sc>{e(steps)}\n\nOutcome 보고: {e(c['outcome_report']['summary'])}</pre>
<div class=ans><b>정답:</b> {e(want(c))}<br><span class=sm>{e(c['why'])}</span></div>
<div class=grid>{cols}</div></section>'''
page=f'''<!DOCTYPE html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>자아 모의 테스트 (Haiku)</title>
<style>body{{font:14px/1.55 -apple-system,system-ui,sans-serif;margin:0;padding:16px;color:#1d1d1f;background:#fafafa;max-width:1200px}}
h1{{font-size:20px}} h3{{font-size:16px;margin:30px 0 6px}} h4{{margin:0 0 8px}} .v{{font-weight:400;color:#666;font-size:13px}}
table{{border-collapse:collapse;background:#fff;width:100%}} td,th{{border:1px solid #ddd;padding:5px 8px;text-align:left;vertical-align:top}}
.ok{{color:#1b7f3b;font-weight:700;margin-right:4px}} .no{{color:#b3261e;font-weight:700;margin-right:4px}}
.grid{{display:grid;grid-template-columns:repeat({len(ARMS)},1fr);gap:12px}} @media(max-width:800px){{.grid{{grid-template-columns:1fr}}}}
.pane{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px;min-width:0}} .run{{border-left:4px solid #ccc;padding:4px 8px;margin:6px 0}}
.okb{{border-color:#1b7f3b}} .nob{{border-color:#b3261e}} .sm{{font-size:12.5px}} .bad{{color:#b3261e}}
pre{{white-space:pre-wrap;word-break:break-word;font:12px/1.45 ui-monospace,Menlo,monospace;background:#f4f4f6;padding:8px;border-radius:6px}}
pre.in{{max-height:500px;overflow:auto}} pre.sc{{background:#fff}} .ans{{background:#eef6ff;border-radius:8px;padding:8px 10px;margin:6px 0 10px}}
.note{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px 12px}} .diff div{{font:12px ui-monospace,Menlo,monospace;white-space:pre-wrap}} .add{{background:#e6f4ea}} .del{{background:#fde8e8}}</style></head><body>
<h1>자아 모의 테스트 — Outcome 닫기에서 무엇을 적는가</h1>
<div class=note>작은 가상 과제(주문 CSV 날짜별 합계 도구) 하나에, 정답이 정해진 Outcome 닫기 장면 12개(A–F 쉬움, G–L 어려움)를 만들었다. 같은 장면을 판마다(고치기 전, 1차 보완, 2차 보완) 안내만 바꿔 Claude Haiku 에 {len([r for r in R if r['arm']=='new' and r['case']=='A'])}번씩 보여 주고, 답을 Core 규칙(거절 여부)과 정답으로 채점했다. 판 사이의 차이는 안내 문단·도구 설명·영수증 한 줄·확인 표시뿐이다(아래 차이 보기). 안내와 도구 설명은 제품 그대로 영어다.<br><br>
{' &nbsp; '.join(f'<b>{LABEL[a]}:</b> 정답 {tot[a][0]}/{tot[a][1]}, Core 거절 {tot[a][2]}' for a in ARMS)}</div>
<h3>요약 (O 정답, X 오답 — 반복마다 하나)</h3><table><tr><th>장면</th><th>무엇을 보나</th><th>정답</th>{''.join(f'<th>{LABEL[a]}</th>' for a in ARMS)}</tr>{grid}</table>
<p class=sm>장면마다 그 순간의 자아 풀이 함께 나온다. A–F 는 작은 풀, G–L 은 비슷한 규칙이 여럿인 큰 풀을 쓴다.</p>
<details><summary>고치기 전 ↔ 1차 보완 입력 차이 (장면 A 기준)</summary><div class="diff pane">{''.join(dline(l) for l in diff)}</div></details>
{sec}</body></html>'''
HTML=f"{RUN}/mock.html" if RUN else D+'/mock.html'
open(HTML,'w').write(page); print(HTML,len(page))
