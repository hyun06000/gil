import json,os,html,sys
D=os.path.dirname(os.path.abspath(__file__))
idx=json.load(open(D+'/cases/index.json'))
res={r['case']:r for r in json.load(open(D+'/results.json'))}
judge=json.load(open(D+'/judge.json')) if os.path.exists(D+'/judge.json') else {}
def esc(s): return html.escape(s or '')
rows=[];detail=[]
tot={'old':{},'new':{}}
for c in idx:
    cid=c['case']; r=res.get(cid,{})
    cells=[]
    for arm in('old','new'):
        a=r.get(arm)
        if not a: cells.append('<td>—</td>'); continue
        for k,v in a['summary'].items(): tot[arm][k]=tot[arm].get(k,0)+v
        tot[arm]['new items']=tot[arm].get('new items',0)+a['n_new']
        tot[arm]['problems']=tot[arm].get('problems',0)+len(a['problems'])
        ops=', '.join(f"{o['op']} {o['id'].split(':')[-1]}"+(f" by {o['by']}" if o['by'] else '') for o in a['ops']) or 'manage 없음'
        bad=f"<div class=bad>{len(a['problems'])}개 거절</div>" if a['problems'] else ''
        cells.append(f'<td>{esc(ops)} · 새 항목 {a["n_new"]}{bad}</td>')
    j=judge.get(cid,'')
    rows.append(f'<tr><td><a href="#{cid}">{cid}</a></td><td>{esc(c["id"])}</td><td>{esc(str(c["verdict"]))}</td>{"".join(cells)}<td class=j>{esc(j)}</td></tr>')
    panes=[]
    for arm in('old','new'):
        pr=open(f'{D}/cases/{cid}.{arm}.prompt.md').read()
        op=f'{D}/cases/{cid}.{arm}.output.md'
        out=open(op).read() if os.path.exists(op) else '(not run)'
        a=r.get(arm) or {}
        probs=''.join(f'<li>{esc(p)}</li>' for p in a.get('problems',[]))
        panes.append(f'''<div class=pane><h4>{ '고치기 전 (12f2dd2)' if arm=='old' else '고친 뒤 (지금)'}</h4>
<div class=lbl>출력 — 모델 답 원문</div><pre class=out>{esc(out)}</pre>
{f'<div class=lbl>Core가 거절했을 것</div><ul class=bad>{probs}</ul>' if probs else ''}
<details><summary>입력 — 프롬프트 전문 ({len(pr):,}자)</summary><pre class=in>{esc(pr)}</pre></details></div>''')
    actual=c.get('actual_self') or '(none)'
    detail.append(f'''<section id="{cid}"><h3>{cid} · {esc(c["id"])} · 판정 {esc(str(c["verdict"]))}</h3>
<div class=lbl>실제 run에서 Luna 에이전트가 이 닫기에 쓴 self (로그 원문)</div><pre class=act>{esc(actual)}</pre>
<div class=grid>{"".join(panes)}</div></section>''')
def totrow(arm): return ', '.join(f'{k} {v}' for k,v in sorted(tot[arm].items()))
page=f'''<!DOCTYPE html><html><head><meta charset="utf-8"><title>자아 재연: Outcome 결정</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
body{{font:14px/1.5 -apple-system,system-ui,sans-serif;margin:0;padding:16px;color:#1d1d1f;background:#fafafa}}
h1{{font-size:20px}} h3{{font-size:15px;margin:28px 0 6px}} h4{{margin:0 0 6px}}
table{{border-collapse:collapse;width:100%;background:#fff;font-size:13px}} td,th{{border:1px solid #ddd;padding:4px 6px;vertical-align:top;text-align:left}}
.grid{{display:grid;grid-template-columns:1fr 1fr;gap:12px}} @media(max-width:800px){{.grid{{grid-template-columns:1fr}}}}
.pane{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px;min-width:0}}
pre{{white-space:pre-wrap;word-break:break-word;font:12px/1.45 ui-monospace,Menlo,monospace;background:#f4f4f6;padding:8px;border-radius:6px;margin:4px 0}}
pre.in{{max-height:520px;overflow:auto}} pre.act{{background:#fff8e6}} .lbl{{font-size:12px;color:#666;margin-top:6px}}
.bad{{color:#b3261e}} .j{{font-size:12px;color:#333}} .note{{background:#fff;border:1px solid #ddd;border-radius:8px;padding:10px 12px}}
</style></head><body>
<h1>자아 재연 — Outcome 닫기 결정, 고치기 전과 뒤</h1>
<div class=note>각 사례는 벤치마크 run 49326581963(self3)과 49424721813(self4)의 실제 Outcome 닫기다. 입력은 run 로그에서 다시 만들었다: 과제, 그 Cycle의 Step들, 에이전트가 쓴 Outcome 보고, 그 순간의 자아 풀. 두 열의 차이는 GIL 안내, gil_close 설명, 영수증 질문 한 줄, 확인 표시뿐이다. 각 답은 다른 맥락 없이 새로 띄운 Claude Sonnet 서브에이전트 하나가 냈다. 벤치마크 모델(gpt-6-luna)이 아니므로, 문구가 모델을 어떻게 이끄는지를 보는 것이지 Luna가 그렇게 한다는 증거는 아니다. 오른쪽 메모는 Claude Code가 이 Cycle의 검사와 답의 근거를 맞춰 읽은 것이다.<br><br>
<b>고치기 전 합계:</b> {esc(totrow('old'))}<br><b>고친 뒤 합계:</b> {esc(totrow('new'))}</div>
<h3>요약</h3><table><tr><th>사례</th><th>출처</th><th>판정</th><th>고치기 전</th><th>고친 뒤</th><th>메모</th></tr>{"".join(rows)}</table>
{"".join(detail)}
</body></html>'''
open(D+'/replay.html','w').write(page); print('written',len(page))
