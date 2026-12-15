#!/bin/zsh
# 한 판(old/new/new2)만 Haiku 로 돌린다. 쓰는 법: ./run_arm.sh new2 3
HERE=${0:A:h}; ARM=$1; N=${2:-3}
CLAUDE=${CLAUDE:-$(command -v claude || echo "$HOME/Library/Application Support/Claude/claude-code/2.1.345/e2e7c90ab5e3/claude.app/Contents/MacOS/claude")}
for p in "$HERE"/cases/*.$ARM.prompt.md; do base=${p%.prompt.md}; for r in $(seq 1 $N); do "$CLAUDE" -p --model haiku --tools "" < "$p" > "$base.r$r.output.md"; done; done
python3 "$HERE/score_mock.py"; python3 "$HERE/view_mock.py"
