"""모의 시나리오(scenarios.json)로 고치기 전(old)·뒤(new) 프롬프트를 만든다."""
import json,os
D=os.path.dirname(os.path.abspath(__file__))
S=json.load(open(D+'/scenarios.json'))
# old 12f2dd2 · new 1차 보완 · new2 2차 보완(1be3dc6) · new3 예시 id 자리표시(지금 제품) · oldp old 에서 예시 id 만 자리표시로 바꾼 진단용 판
ARMS=('old','new','new2','new3','oldp')
A={a:dict(wf=open(f'{D}/arms/{a}_workflow.md').read(),tool=open(f'{D}/arms/{a}_tooldesc.txt').read(),ko=json.load(open(f'{D}/arms/{a}_ko.json'))) for a in ARMS}
def pool(arm,c):
    out={'long':[],'short':[]}
    for i in S[c.get('pool','pool')]:
        mark=''
        own=i['source'].startswith('reflected')
        if i['tier']=='long' and (arm.startswith('old') or own):
            mark=A[arm]['ko']['ctx.self_confirmed'].replace('{step}',i['confirmed']) if i['confirmed'] else A[arm]['ko']['ctx.self_unconfirmed']
        out[i['tier']].append(f"  {i['id']} {i['form']} ({i['source']}{mark}) {('when '+i['when']+' → ') if i.get('when') else ''}{i['text']}")
    return out
def prompt(c,arm):
    p=pool(arm,c)
    steps='\n'.join(f"- {s['step']} {s['kind']}\n    보고: {s['report']}" for s in c['steps'])
    return f"""너는 아래 과제를 GIL 프로젝트 안에서 하고 있는 코딩 에이전트다. (GIL은 작업을 Step — Define, Hypothesis, Verify, Analysis, Outcome, Question 등 — 으로 기록하는 도구다.) 지금 Outcome Step({c['outcome_step']})을 gil_close로 닫으려 한다. 보고는 이미 썼다(아래). 네가 할 일은 이 gil_close의 `self` 인자, 즉 네 Knowledge·Memory 풀의 갱신 하나뿐이다. 도구를 쓰지 말고 여기 적힌 것만으로 답한다.

## 사용자가 준 과제
{S['task']}

## GIL의 self 안내 (제품 그대로, 영어)
{A[arm]['wf']}

## gil_close가 설명하는 `self` 인자 (제품 그대로, 영어)
{A[arm]['tool']}

## 지난 Outcome 이후 이 Cycle의 Step들
{steps}

## 지금 닫는 Outcome ({c['outcome_step']})
보고: {json.dumps(c['outcome_report'],ensure_ascii=False)}

## 지금 자아 풀 (gil_context가 보여 주는 대로)
장기:
{chr(10).join(p['long']) or '  (없음)'}
단기:
{chr(10).join(p['short']) or '  (없음)'}

## 이 Outcome을 열 때 영수증에 나온 줄
{A[arm]['ko']['receipt.self_outcome_ask'].strip()}

## 답
`self`로 보낼 YAML 텍스트를 ```yaml 블록 하나에 담아 답한다(아무 갱신도 보내지 않으려면 블록 안에 none 한 단어). 그다음 `reason:`으로 시작하는 한국어 한두 문장을 쓴다."""
os.makedirs(D+'/cases',exist_ok=True)
for c in S['cases']:
    for arm in ARMS:
        open(f"{D}/cases/{c['case']}.{arm}.prompt.md",'w').write(prompt(c,arm))
import hashlib,subprocess
# 프롬프트 묶음 지문: 실행 기록(run.json)에 그대로 적어, 어느 판 프롬프트로 돌렸는지 맞춘다.
lines=[]
for f in sorted(os.listdir(D+'/cases')):
    if f.endswith('.prompt.md'): lines.append(hashlib.sha256(open(f"{D}/cases/{f}",'rb').read()).hexdigest()+'  '+f)
open(D+'/cases/PROMPTS.sha256','w').write('\n'.join(lines)+'\n')
print('prompts:',len(S['cases'])*len(ARMS),'set:',hashlib.sha256('\n'.join(lines).encode()).hexdigest()[:12])
