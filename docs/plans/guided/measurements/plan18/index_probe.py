#!/usr/bin/env python3
import json, os, subprocess, statistics
from pathlib import Path
B='/tmp/470M1-plan17/baseline/target/release/470MI'
C='/tmp/470M1-g8/target-cand/release/470MI'
S=json.loads(Path('/workspace/470M1/docs/plans/guided/measurements/plan17/strong-baseline/summary.json').read_text())
ids=['1afa6ba696a7','889610a7f3d7','dfc0cc9f9cf8','c2bf494a61e0','8ac94bdaadd9','b9a7ed7eb368']
fen={c['id']:c['fen'] for c in S['cells']}
VAR={'base':(B,{}),'c128flat':(C,{'G8_TABLE_MB':'128','G8_INDEX':'flat'}),'c144':(C,{'G8_TABLE_MB':'144'})}
def run(b,fen,env):
    e=os.environ.copy(); e.update(env)
    p=subprocess.run(['taskset','-c','4',b,'prove',fen,'--seconds','10','--memory','192','--json'],capture_output=True,text=True,env=e)
    lines=[l for l in p.stdout.splitlines() if l.startswith('{')]
    return json.loads(lines[-1])
out={}
for cid in ids:
    out[cid]={k:[] for k in VAR}
    for r in range(3):
        for k,(b,e) in VAR.items():
            j=run(b,fen[cid],e)
            out[cid][k].append({'ms':j['ms'],'nodes':j.get('nodes'),'evals':j.get('child_evals'),'mate':j.get('mate'),'found':j.get('found')})
    print(cid,flush=True)
    for k,xs in out[cid].items():
        ms=statistics.median(x['ms'] for x in xs); nodes=xs[0]['nodes']
        print(' ',k,'ms',ms,'nodes',nodes,'ms_list',[x['ms'] for x in xs])
Path('/tmp/470M1-g8/index_probe.json').write_text(json.dumps(out,indent=2)+'\n')
