import json, subprocess, sys, os, itertools
from concurrent.futures import ThreadPoolExecutor
FENS=json.load(open("/tmp/470M1-perf-probe/fens.json"))
B="/tmp/470M1-bins/probe-arms/470MI"
cpu_iter=itertools.cycle([1,2,3,4])
def run(arm,cid,seed,evals):
    env=dict(os.environ)
    env.update({"EPS4":{"ARM_EPS":"4"},"EPS16":{"ARM_EPS":"16"},"WPNS_and":{"ARM_WPNS":"and"},"WPNS_both":{"ARM_WPNS":"both"}}.get(arm,{}))
    argv=["taskset","-c",str(next(cpu_iter)),B,"prove",FENS[cid],"--threads","1","--seconds","40","--memory","192","--json","--seed",str(seed),"--evals",str(evals)]
    p=subprocess.run(argv,capture_output=True,text=True,env=env)
    row=json.loads(p.stdout.strip().splitlines()[-1]) if p.stdout.strip() else {}
    reason=("found" if row.get("found") else
            "evals" if row.get("child_evals",0)>=evals else
            "wall" if row.get("ms",0)>=39500 else ("killed" if p.returncode<0 else "other"))
    return {"cell":cid,"seed":seed,"arm":arm,"found":row.get("found"),"mate":row.get("mate"),
            "nodes":row.get("nodes"),"child_evals":row.get("child_evals"),
            "expansions":row.get("expansions"),"ms":row.get("ms"),"eval_cap":evals,"stop":reason,"rc":p.returncode}
base=json.load(open("base.json"))
have={(r["cell"],r["seed"]) for r in base}
jobs=[(c,s) for c in FENS for s in (1,2,3) if (c,s) not in have]
print("base jobs left:",len(jobs))
res=[]
with ThreadPoolExecutor(4) as ex:
    futs=[ex.submit(run,"base",c,s,280000000) for c,s in jobs]
    for f in futs:
        r=f.result(); print(r,flush=True); res.append(r)
base+=res
json.dump(base,open("base.json","w"),indent=1)
print("base done:",len(base))
# phase 2: arms
ARMS=["EPS4","EPS16","WPNS_and","WPNS_both"]
bmap={(r["cell"],r["seed"]):r for r in base}
jobs=[(a,c,s) for a in ARMS for (c,s),r in bmap.items()]
print("arm jobs:",len(jobs))
res=[]
with ThreadPoolExecutor(4) as ex:
    futs=[ex.submit(run,a,c,s,min(3*bmap[(c,s)]["child_evals"],280000000)) for a,c,s in jobs]
    for f in futs:
        r=f.result(); print(r,flush=True); res.append(r)
json.dump({"base":base,"arms":res},open("results-raw.json","w"),indent=1)
print("arms done:",len(res))
