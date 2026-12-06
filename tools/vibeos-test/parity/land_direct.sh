#!/usr/bin/env bash
# land --direct refusal parity: each scenario through both doors, against a SCRATCH bare
# origin. Nothing here can reach the real origin: each clone's only remote is $S/origin.git.
# Run from any checkout: `bash tools/vibeos-test/parity/land_direct.sh <scratch dir>`. Builds a
# --shared bare origin of origin/master plus py/nat clones, runs every scenario through
# both doors, and writes normalized summaries to <dir>/out/<scenario>.<door>.norm.
# Stage ORDER may differ (Python records its concurrent preflights in completion order);
# compare with `diff <(sort a) <(sort b)`.
set -u
S=${1:?usage: land_direct.sh <empty scratch dir> (ONLY=extra for cold+premerge only)}; mkdir -p "$S"; S=$(cd "$S" && pwd)
SRC=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
PY=${PY:-python3}  # needs the Python door's deps (the repo .venv)
NAT=$SRC/.cache/vibeos-test/vibeos-test
[ -x "$NAT" ] || NAT=$SRC/tools/vibeos-test/target/release/vibeos-test
B=$(git -C "$SRC" rev-parse origin/master)
export VIBEOS_ROOT=$S/no-fleet VIBEOS_HOSTLOCK_DIR=$S/hl GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t \
  GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir -p "$S/hl" "$S/out"

setup() {
  [ -d "$S/origin.git" ] || git clone -q --bare --shared "$SRC" "$S/origin.git"
  for d in py nat; do
    [ -d "$S/$d" ] || { git clone -q --shared --no-checkout "$S/origin.git" "$S/$d" &&
      git -C "$S/$d" checkout -q -B lane "$B"; }
    git -C "$S/$d" remote -v | grep -q "$S/origin.git" || { echo "REMOTE NOT SCRATCH"; exit 9; }
  done
}

# reset <door>: origin master = B, lane = B, clean tree, no hooks, no stamps
reset() {
  local c=$S/$1
  git --git-dir="$S/origin.git" update-ref refs/heads/master "$B"
  git -C "$c" merge --abort 2>/dev/null
  git -C "$c" fetch -q origin
  git -C "$c" checkout -q -f -B lane "$B"
  git -C "$c" clean -qfd -e .build-tools >/dev/null
  rm -f "$c/.git/hooks/pre-push" "$c"/.git/vibeos-gate-stamps/*.json
}
docs_commit() { echo "$2" >> "$S/$1/docs/landpar-note.md"; git -C "$S/$1" add docs/landpar-note.md; git -C "$S/$1" commit -qm "$2"; }
fake_gate() {
  printf '#!/bin/bash\n[ "$1" = gate ] && { echo "FAKE GATE exit %s"; exit %s; }\nexit 3\n' "$2" "$2" > "$S/$1/vibeos-cli"
  git -C "$S/$1" commit -qam "fake gate $2"
}
# an origin-only commit on top of B touching <file> with <text>
origin_commit() {
  local tmp=$S/tmpwt; rm -rf "$tmp"; git --git-dir="$S/origin.git" worktree add -q --detach "$tmp" "$B" 2>/dev/null
  echo "$2" >> "$tmp/$1"; git -C "$tmp" add "$1"; git -C "$tmp" commit -qm "origin: $2"
  local x; x=$(git -C "$tmp" rev-parse HEAD); git --git-dir="$S/origin.git" worktree remove --force "$tmp"
  echo "$x"
}
stamp() { # <door> <age_s> <arches json>
  local c=$S/$1 tree; tree=$(git -C "$c" rev-parse 'HEAD^{tree}'); mkdir -p "$c/.git/vibeos-gate-stamps"
  python3 -c "import json,time;print(json.dumps({'tree':'$tree','time':time.time()-$2,'arches':$3}))" > "$c/.git/vibeos-gate-stamps/t.json"
}

run_door() { # <door> <scenario> <flags...>
  local d=$1 sc=$2; shift 2
  local art=$S/art/$sc.$d; rm -rf "$art"; mkdir -p "$art"
  if [ "$d" = py ]; then
    (cd "$S/py" && VIBEOS_ARTIFACT_ROOT=$art PYTHONPATH=$S/py timeout 900 "$PY" -m tests.qemu.cli land --direct "$@") > "$S/out/$sc.$d.txt" 2>&1
  else
    (cd "$S/nat" && VIBEOS_ARTIFACT_ROOT=$art timeout 900 "$NAT" --root "$S/nat" cli land --direct "$@") > "$S/out/$sc.$d.txt" 2>&1
  fi
  local rc=$?
  local om; om=$(git --git-dir="$S/origin.git" rev-parse refs/heads/master)
  local head; head=$(git -C "$S/$d" rev-parse HEAD)
  local where=other; [ "$om" = "$B" ] && where=unchanged; [ "$om" = "$head" ] && where=HEAD
  local dirty; dirty=$(git -C "$S/$d" status --porcelain --untracked-files=no | wc -l)
  python3 - "$art" "$rc" "$where" "$dirty" "$S" > "$S/out/$sc.$d.norm" <<'EOF'
import json,re,sys,glob
art,rc,where,dirty=sys.argv[1:5]
s=sorted(glob.glob(art+'/*/summary.json'))
d=json.load(open(s[-1])) if s else {}
def n(t):
    t=re.sub(r'[0-9a-f]{12,40}','SHA',str(t)); t=re.sub(re.escape(sys.argv[5])+r'[^\s)]*','PATH',t)
    t=re.sub(r'\(\d+s\)','(Ns)',t); t=re.sub(r'pid=\d+','pid=N',t); return t
print('rc',rc,'origin',where,'dirty',dirty)
print('verdict',d.get('verdict'),'class',d.get('classification'))
for st in d.get('stages',[]): print(' ',st['name'],st['status'],n(st['detail'])[:220])
EOF
}

both() { # <scenario> <prep-function> <flags...>
  local sc=$1 prep=$2; shift 2
  for d in py nat; do reset $d; $prep $d; run_door $d "$sc" "$@"; done
  if diff -q "$S/out/$sc.py.norm" "$S/out/$sc.nat.norm" >/dev/null; then r=SAME; else r=DIFF; fi
  echo "== $sc: $r :: $(head -2 "$S/out/$sc.py.norm" | tr '\n' ' ')"
}

p_dirty()    { docs_commit $1 "lane note"; echo dirty >> "$S/$1/README.md"; }
p_detached() { docs_commit $1 "lane note"; git -C "$S/$1" checkout -q --detach; }
p_nothing()  { :; }
p_docs()     { docs_commit $1 "lane note"; }
p_ahead()    { docs_commit $1 "lane note"; git --git-dir="$S/origin.git" update-ref refs/heads/master "$X_OK"; }
p_conflict() { docs_commit $1 "lane note"; git --git-dir="$S/origin.git" update-ref refs/heads/master "$X_CONFLICT"; }
p_red()      { fake_gate $1 1; }
p_green()    { fake_gate $1 0; }
p_stale()    { fake_gate $1 1; stamp $1 $((25*3600)) '["i386","amd64","arm64"]'; }
p_partial()  { fake_gate $1 1; stamp $1 60 '["i386","amd64"]'; }
p_fresh()    { fake_gate $1 1; stamp $1 60 '["i386","amd64","arm64"]'; }
p_race()     { docs_commit $1 "lane note"
  printf '#!/bin/bash\ngit --git-dir=%s update-ref refs/heads/master %s\n' "$S/origin.git" "$X_OK" > "$S/$1/.git/hooks/pre-push"
  chmod +x "$S/$1/.git/hooks/pre-push"; }
p_locked()   { docs_commit $1 "lane note"; }

p_cold()     { fake_gate $1 0; }
p_premerge() { fake_gate $1 0; git --git-dir="$S/origin.git" update-ref refs/heads/master "$X_VCLI"; }
setup
X_VCLI=$(origin_commit vibeos-cli "# origin edits the wrapper too")
X_OK=$(origin_commit docs/landpar-other.md "other lane's doc")
X_CONFLICT=$(origin_commit docs/landpar-note.md "origin's conflicting line")
if [ "${ONLY:-}" = extra ]; then
  both cold      p_cold
  both premerge  p_premerge --cold
  echo DONE; exit 0
fi
both dirty     p_dirty    --skip-lint
both detached  p_detached --skip-lint
both nothing   p_nothing  --skip-lint
both dryrun    p_docs     --dry-run
both docs      p_docs
both ahead     p_ahead
both conflict  p_conflict
both red       p_red      --cold --skip-lint
both green     p_green    --cold --skip-lint
both stale     p_stale    --cold --skip-lint
both partial   p_partial  --cold --skip-lint
both fresh     p_fresh    --cold --skip-lint
both race      p_race
# lock held by a live foreign holder for the whole run
python3 - "$S/hl/land" <<'EOF' &
import fcntl,json,os,sys,time
f=open(sys.argv[1],'a+'); fcntl.flock(f,fcntl.LOCK_EX); f.truncate(0)
f.write(json.dumps({"v":1,"kind":"land:someone-else","pid":os.getpid(),"cwd":"/elsewhere"})); f.flush()
time.sleep(120)
EOF
HOLDER=$!; sleep 1
both locked p_locked --queue-timeout 3
kill $HOLDER
echo DONE
