#!/bin/zsh
# 이 모의 테스트를 내 컴퓨터에서 Haiku 로 직접 돌린다.
# 먼저 한 번: 터미널에서 claude 를 열고 /login (또는 아래 CLAUDE 경로로 `"$CLAUDE" /login`).
# 쓰는 법: ./run_local.sh [반복 횟수, 기본 3]
set -e
HERE=${0:A:h}
CLAUDE=${CLAUDE:-$(command -v claude || echo "$HOME/Library/Application Support/Claude/claude-code/2.1.345/e2e7c90ab5e3/claude.app/Contents/MacOS/claude")}
N=${1:-3}
python3 "$HERE/build_mock.py"
for p in "$HERE"/cases/*.prompt.md; do
  base=${p%.prompt.md}
  for r in $(seq 1 $N); do
    out="$base.r$r.output.md"
    echo "→ ${out:t}"
    "$CLAUDE" -p --model haiku --tools "" < "$p" > "$out"
  done
done
python3 "$HERE/score_mock.py"
python3 "$HERE/view_mock.py"
open "$HERE/mock.html"
