"""채점 결과(results.json)를 읽어 한국어 뷰어 mock.html 을 만든다.

쓰는 법: view_mock.py            mock_results.json → mock.html
         view_mock.py DIR        DIR/results.json → DIR/mock.html (모델명은 results.json 에 담긴 run.json 에서 읽는다)
"""
import json,os,html,difflib
D=os.path.dirname(os.path.abspath(__file__))
S=json.load(open(D+'/scenarios.json')); import sys
RUN=os.path.abspath(sys.argv[1]) if len(sys.argv)>1 else None
DATA=json.load(open(f"{RUN}/results.json" if RUN else D+'/mock_results.json'))
R=DATA['rows']; META=DATA.get('run') or {}; SUM=DATA['summary']; COMMON=DATA['common_cases']; KEY=DATA.get('key','selfmock@2')
MODEL=(META.get('model') or {}).get('id') or 'Claude Haiku'
WHO=MODEL+(f" · effort {META['model']['effort']}" if (META.get('model') or {}).get('effort') else '')+(f" · {META['runner']['name']}" if META.get('runner') else '')
RUNLINE=(f"실행 {META['run_id']} · 프롬프트 묶음 {META.get('prompt_set','?')}" if META.get('run_id') else '실행 기록(run.json) 없음: cases/ 의 로컬 출력')
e=lambda s:html.escape(str(s or ''))
ARMS=[a for a in('old','oldp','new','new2','new3') if any(r['arm']==a for r in R)]
LABEL={'old':'고치기 전 (12f2dd2)','new':'1차 보완 (confirm·결과만 by)','new2':'2차 보완 (따른 것 ≠ 시험, when 규칙)','new3':'3차 보완 (예시 id 자리표시)','oldp':'고치기 전 + 예시 id 자리표시 (진단용)'}
def want(c):
    m=c['expect']['must']; n=c['expect'].get('must_not',[])
    s=', '.join(f"{w.replace('|',' 또는 ')} {i}" for w,i in m) if m else '시험된 기존 항목 없음 (새 항목은 괜찮음)'
    return s+(''.join(f" · 하면 안 됨: {w.replace('|',' 또는 ')} {i}" for w,i in n))
po=open(f"{D}/cases/A.old.prompt.md").read().splitlines(); pn=open(f"{D}/cases/A.new.prompt.md").read().splitlines()
diff=[l for l in difflib.unified_diff(po,pn,'고치기 전','고친 뒤',n=0,lineterm='') if not l.startswith('@@')]
def dline(l): 
    cls='add' if l.startswith('+') and not l.startswith('+++') else 'del' if l.startswith('-') and not l.startswith('---') else ''
    return f'<div class="{cls}">{e(l)}</div>'
def mark(r): return ('<span class="fm">F</span>' if r['status']=='format_error' else f'<span class="{"ok" if r["ok"] else "no"}">{"O" if r["ok"] else "X"}</span>')
def verdict(r): return '형식 실패' if r['status']=='format_error' else '정답' if r['ok'] else '오답'
def cls(r): return 'fmb' if r['status']=='format_error' else 'okb' if r['ok'] else 'nob'
def totline(a):
    t,k=SUM[a]['all'],SUM[a]['common']
    return (f"<b>{LABEL[a]}:</b> 정답 {t['ok']}/{t['n']} · 판단 {t['judgement_ok']}/{t['n']} · 모의 거절 {t['mock_refused']} · 형식 실패 {t['format_error']}"
            f" · 정리 조작을 한 표본 {t['housekeeping']} · 공통 지원 장면 {k['ok']}/{k['n']} · @2 엄격 기준 {t['ok_strict']}/{t['n']}")
def axes(r):
    if r['status']=='format_error': return ''
    j='<span class="ok">판단 O</span>' if r['judgement_ok'] else '<span class="no">판단 X</span>'
    o='<span class="no">조작: 모의 거절</span>' if r['mock_refused'] else '<span class="ok">조작 O</span>'
    h=f"<span class=\"hk\">정리: {e(', '.join(r['housekeeping']))}</span>" if r['housekeeping'] else '정리 없음'
    return f'<div class=sm>{j} · {o} · {h}</div>'
grid=''
for c in S['cases']:
    cells=''
    for a in ARMS:
        rs=[r for r in R if r['case']==c['case'] and r['arm']==a]
        cells+='<td>'+''.join(mark(r) for r in rs)+'</td>'
    grid+=f'<tr><td><a href="#{c["case"]}">{c["case"]}</a>{"" if c["case"] in COMMON else " †"}</td><td>{e(c["title"])}</td><td>{e(want(c))}</td>{cells}</tr>'
sec=''
def pool_text(c): return '\n'.join(f"{i['id']}  [{'장기' if i['tier']=='long' else '단기'}] {i['form']} — {i['text']}  (출처: {i['source']})" for i in S[c.get('pool','pool')])
for c in S['cases']:
    steps='\n'.join(f"{s['step']} {s['kind']}: {s['report']}" for s in c['steps'])
    cols=''
    for a in ARMS:
        rs=[r for r in R if r['case']==c['case'] and r['arm']==a]
        runs=''.join(f'''<div class="run {cls(r)}"><b>{r['run']} — {verdict(r)}</b>
{axes(r)}<div class=sm>모델이 한 일: {e(', '.join(r['ops']) or 'manage 없음')}{(' · 새 항목: '+e(' / '.join(map(str,r['new'])))) if r['new'] else ''}{(' · 닫히지 않은 블록에서 읽힌 것(채점에는 안 씀): '+e(', '.join(r['salvaged_ops']))) if r.get('salvaged_ops') else ''}</div>
{''.join(f'<div class="sm bad">✗ {e(w)}</div>' for w in r['why'])}
<details><summary>모델 답 원문</summary><pre>{e(r['raw'])}</pre></details></div>''' for r in rs)
        pr=open(f"{D}/cases/{c['case']}.{a}.prompt.md").read()
        cols+=f'''<div class=pane><h4>{LABEL[a]}</h4>{runs}
<details><summary>모델에 들어간 입력 전문 ({len(pr):,}자)</summary><pre class=in>{e(pr)}</pre></details></div>'''
    sec+=f'''<section id="{c['case']}"><h3>{c['case']}. {e(c['title'])} <span class=v>Outcome {c['outcome_step']} · {e(c['outcome_report']['verdict'])}</span></h3>
<details><summary>이 장면의 자아 풀</summary><pre class=sc>{e(pool_text(c))}</pre></details><pre class=sc>{e(steps)}\n\nOutcome 보고: {e(c['outcome_report']['summary'])}</pre>
<div class=ans><b>정답:</b> {e(want(c))}<br><span class=sm>{e(c['why'])}</span></div>
<div class=grid>{cols}</div></section>'''
page=f'''<!DOCTYPE html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>자아 모의 테스트 ({e(MODEL)})</title>
<style>body{{font:14px/1.55 -apple-system,system-ui,sans-serif;margin:0;padding:16px;color:#1d1d1f;background:#fafafa;max-width:1200px}}
h1{{font-size:20px}} h3{{font-size:16px;margin:30px 0 6px}} h4{{margin:0 0 8px}} .v{{font-weight:400;color:#666;font-size:13px}}
table{{border-collapse:collapse;background:#fff;width:100%}} td,th{{border:1px solid #ddd;padding:5px 8px;text-align:left;vertical-align:top}}
.ok{{color:#1b7f3b;font-weight:700;margin-right:4px}} .no{{color:#b3261e;font-weight:700;margin-right:4px}}
.grid{{display:grid;grid-template-columns:repeat({len(ARMS)},1fr);gap:12px}} @media(max-width:800px){{.grid{{grid-template-columns:1fr}}}}
.pane{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px;min-width:0}} .run{{border-left:4px solid #ccc;padding:4px 8px;margin:6px 0}}
.okb{{border-color:#1b7f3b}} .nob{{border-color:#b3261e}} .fmb{{border-color:#b26a00}} .hk{{color:#6b4fbb}} .fm{{color:#b26a00;font-weight:700;margin-right:4px}} .sm{{font-size:12.5px}} .bad{{color:#b3261e}}
pre{{white-space:pre-wrap;word-break:break-word;font:12px/1.45 ui-monospace,Menlo,monospace;background:#f4f4f6;padding:8px;border-radius:6px}}
pre.in{{max-height:500px;overflow:auto}} pre.sc{{background:#fff}} .ans{{background:#eef6ff;border-radius:8px;padding:8px 10px;margin:6px 0 10px}}
.note{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px 12px}} .diff div{{font:12px ui-monospace,Menlo,monospace;white-space:pre-wrap}} .add{{background:#e6f4ea}} .del{{background:#fde8e8}}</style></head><body>
<h1>자아 모의 테스트 — Outcome 닫기에서 무엇을 적는가</h1>
<p class=sm><b>모델:</b> {e(WHO)} &nbsp;·&nbsp; {e(RUNLINE)}</p>
<div class=note>작은 가상 과제(주문 CSV 날짜별 합계 도구) 하나에, 정답이 정해진 Outcome 닫기 장면 12개(A–F 쉬움, G–L 어려움)를 만들었다. 같은 장면을 판마다(고치기 전, 1차 보완, 2차 보완) 안내만 바꿔 {e(MODEL)} 에 {len([r for r in R if r['arm']=='new' and r['case']=='A'])}번씩 보여 주고, 답을 정답과 대조해 채점했다. 채점 기준은 {e(KEY)} 이다. selfmock@3 은 답을 셋으로 나눠 본다: <b>판단</b>(시험된 항목을 골랐고 맞았다·틀렸다의 방향이 맞는가 — by 가 달린 조작과 confirm·revise·demote 만 본다), <b>조작</b>(Core 가 받을 조작인가), <b>정리</b>(by 없는 promote·keep·forget·recall — 안내가 허용하는 단기 정리라 정답 없이 기록만 한다). 정답은 판단이 맞고 모의 거절이 없고 형식이 맞는 답이다. selfmock@2 는 정리 조작도 오답으로 셌다. "모의 거절"은 채점기가 Core 규칙을 흉내 낸 추정이며 실제 Core 검증이 아니다. "형식 실패"(F)는 yaml 블록이 없거나 닫히지 않았거나 해석되지 않은 답으로, 오답과 따로 센다. † 표시 장면은 정답이 confirm 을 요구해 고치기 전 판이 표현할 수 없으므로 "공통 지원 장면" 점수에서 뺀다. 판 사이의 차이는 안내 문단·도구 설명·영수증 한 줄·확인 표시뿐이다(아래 차이 보기). 안내와 도구 설명은 제품 그대로 영어다.<br><br>
{'<br>'.join(totline(a) for a in ARMS)}</div>
<h3>요약 (O 정답, X 오답, F 형식 실패 — 반복마다 하나)</h3><table><tr><th>장면</th><th>무엇을 보나</th><th>정답</th>{''.join(f'<th>{LABEL[a]}</th>' for a in ARMS)}</tr>{grid}</table>
<p class=sm>장면마다 그 순간의 자아 풀이 함께 나온다. A–F 는 작은 풀, G–L 은 비슷한 규칙이 여럿인 큰 풀을 쓴다.</p>
<details><summary>고치기 전 ↔ 1차 보완 입력 차이 (장면 A 기준)</summary><div class="diff pane">{''.join(dline(l) for l in diff)}</div></details>
{sec}</body></html>'''
HTML=f"{RUN}/mock.html" if RUN else D+'/mock.html'
open(HTML,'w').write(page); print(HTML,len(page))
