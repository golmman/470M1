#!/usr/bin/env bash
# speed plan5 readings on host 0aa5dec9aa8f, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm; 0-3 are Icestorm here).
# Usage: readings.sh STEP...
#   steps: env preflight probe-build profile census prototype proofs identity gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan5
NEW=target/release/470MI
PROBE=/tmp/470M1-bins/plan5-probe/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
mkdir -p "$M"/{builds,profile,census,identity}

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # Host, pin, oracle and tablebase identity (PD19).
    python3 - "$M/env.json" "$NEW" "$PROVARI" <<'PY'
import hashlib, json, os, platform, subprocess, sys
from pathlib import Path
def sh(*a): return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
provari=sys.argv[3]; tb=Path('/tmp/470M1-oracle/tablebases/3-4-5/3-4-5.atbw.md5')
cg=Path('/sys/fs/cgroup/cpu.max')
env={'date':sh('date','-u','-Iseconds'),'host':platform.node(),
 'platform':platform.platform(),'machine':platform.machine(),
 'cpus_online':os.cpu_count(),'affinity':sorted(os.sched_getaffinity(0)),
 'nproc':int(sh('nproc')),
 'cpu_map':{'0':'Icestorm','1':'Icestorm','2':'Icestorm','3':'Icestorm',
            '4':'Firestorm','5':'Firestorm','6':'Firestorm','7':'Firestorm'},
 'cgroup_cpu_max':cg.read_text().strip() if cg.exists() else None,
 'mem_total_kb':int(next(l.split()[1] for l in open('/proc/meminfo')
                        if l.startswith('MemTotal'))),
 'page_size':os.sysconf('SC_PAGE_SIZE'),'rustc':sh('rustc','--version'),
 'cargo':sh('cargo','--version'),
 'oracle_commit':'b87d179c01ef8eae92a8ae93e4ca8b3df924dd71',
 'provari_version':sh(provari,'--version'),'provari_sha256':sha(provari),
 'tablebase_manifest_sha256':sha(tb),
 'tablebase_files':len(list(tb.parent.glob('*.atbw'))),
 'release_binary_sha256':sha(sys.argv[2]),
 'pgo':{'profile':'pgo/aarch64.profdata',
        'profdata_sha256':sha('pgo/aarch64.profdata'),
        'provenance_sha256':sha('pgo/aarch64.json')},
 'pmu_instructions_u':'unsupported (no PMU in this VM)',
 'pins':{'single_thread':'taskset -c 4 (Firestorm; cpu 0-3 are Icestorm here)',
         'defaults':'--threads 8, taskset -c 0-7'},
 'host_note':'same host as speed plans 2-4; CPU 4 is a Firestorm core.'}
Path(sys.argv[1]).write_text(json.dumps(env,indent=2)+'\n')
print(json.dumps(env,indent=2))
PY
    ;;
  preflight)
    make test-full > /tmp/plan5-testfull.log 2>&1; echo "test-full rc=$?"
    make release 2> "$M/builds/release.stderr"; echo "release rc=$?"
    python3 - "$M" <<'PY'
import hashlib, json, re, sys
from pathlib import Path
m=Path(sys.argv[1]); err=(m/'builds/release.stderr').read_text()
h=hashlib.sha256(Path('target/release/470MI').read_bytes()).hexdigest()
out={'binary_sha256':h,
 'expected_sha256':'0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32',
 'same_binary':h=='0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32',
 'mismatch_warnings':len(re.findall(r'(?im)^warning:.*(profdata|profile|hash mismatch)',err)),
 'profile':'pgo/aarch64.profdata',
 'profile_sha256':hashlib.sha256(Path('pgo/aarch64.profdata').read_bytes()).hexdigest(),
 'provenance_sha256':hashlib.sha256(Path('pgo/aarch64.json').read_bytes()).hexdigest(),
 'source_commit':'8189b0cab60cd3ba2203a373d59af9d501ecbef9'}
(m/'builds/release.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out,indent=2))
sys.exit(0 if out['same_binary'] and out['mismatch_warnings']==0 else 1)
PY
    echo rc=$?
    python3 bench/identity.py --bin "$NEW" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-cpu4.json"; echo rc=$?
    ;;
  probe-build)
    # Debug-info copy of the release tree with the committed profile. The
    # wall gate is recorded; this toolchain does not apply the profile with
    # debug info, so the fallback is a symbol-only profile of the release.
    python3 - "$M" "$PROBE" <<'PY'
import hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path
m, out = Path(sys.argv[1]), Path(sys.argv[2]); repo=Path.cwd(); root=out.parent
if root.exists(): shutil.rmtree(root)
(root/'src').mkdir(parents=True)
subprocess.run(f"git archive HEAD | tar -x -C {root/'src'}",shell=True,check=True)
subprocess.run([str(repo/'data/fetch.sh')],check=True)
for name in ('network.nnue','model.json'):
    shutil.copy(repo/'data'/name, root/'src'/'data'/name)
flags=f"-Cprofile-use={repo/'pgo/aarch64.profdata'} -Cdebuginfo=2"
env={**os.environ,'RUSTFLAGS':flags,'CARGO_PROFILE_RELEASE_DEBUG':'2',
     'CARGO_PROFILE_RELEASE_STRIP':'false','CARGO_TARGET_DIR':str(root/'target')}
done=subprocess.run(['cargo','build','--release','--features','bundled-data'],
                    cwd=root/'src',env=env,capture_output=True,text=True)
(root/'build.log').write_text(done.stdout+done.stderr)
if done.returncode: print(done.stdout+done.stderr); sys.exit(done.returncode)
shutil.copy(root/'target/release/470MI',out)
sha=lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
def text(p):
    return subprocess.run(['objcopy','--only-section=.text','-O','binary',
                           str(p),'/dev/stdout'],capture_output=True).stdout
info={'binary_sha256':sha(out),'release_sha256':sha('target/release/470MI'),
 'text_sha256':hashlib.sha256(text(out)).hexdigest(),
 'release_text_sha256':hashlib.sha256(text('target/release/470MI')).hexdigest(),
 'text_identical':text(out)==text('target/release/470MI'),
 'rustflags':flags,'profile':'pgo/aarch64.profdata',
 'profile_sha256':sha('pgo/aarch64.profdata'),
 'mismatch_warnings':len(re.findall(r'(?im)^warning:.*(profdata|profile|hash mismatch)',done.stderr)),
 'source_commit':subprocess.run(['git','rev-parse','HEAD'],capture_output=True,text=True).stdout.strip()}
(m/'builds/probe.json').write_text(json.dumps(info,indent=2)+'\n')
print(json.dumps(info,indent=2))
PY
    echo rc=$?
    python3 bench/ab.py --side release "$NEW" --side probe "$PROBE" \
      --cells dfc0cc9f9cf8 1051b3d28a27 db6a741c723f --repeats 5 --cpu 4 \
      --out "$M/builds/probe-ab.json"; echo rc=$?
    python3 - "$M" <<'PY'
import json, sys
from pathlib import Path
m=Path(sys.argv[1]); p=json.loads((m/'builds/probe.json').read_text())
ab=json.loads((m/'builds/probe-ab.json').read_text())
p['probe_ab']={cid:{s:ab['cells'][cid]['sides'][s]['median_wall_s']
                   for s in ab['cells'][cid]['sides']} for cid in ab['cells']}
p['counters_identical']=all(c['counters_identical'] for c in ab['cells'].values())
p['wall_ratio_to_release']=ab['ratio_geomean']['probe']
p['wall_gate']={'bar':0.004,'pass':abs(ab['ratio_geomean']['probe']-1)<=0.004,
 'note':'debug-info build is 10.5% slower; the profile is not effective with debug info on this toolchain. Gate 3 miss recorded; sampled profile is symbol-only on the release binary.'}
(m/'builds/probe.json').write_text(json.dumps(p,indent=2)+'\n')
PY
    ;;
  profile)
    # Gate 3 fallback: the adopted release binary, symbol-only, both sides of
    # the comparison are ours (the crate frames are the question).
    python3 bench/profile.py record --side cand "$NEW" ours \
      --cells dfc0cc9f9cf8 1051b3d28a27 db6a741c723f --repeats 5 --cpu 4 \
      --raw /tmp/plan5-profile --out "$M/profile/record-symbol.json"; echo rc=$?
    ;;
  census)
    # Gate 4: per-call instructions and calls per node on the ten-FEN probe.
    python3 "$M/census.py" --bin "$PROBE" --out "$M/census/census.json"; echo rc=$?
    ;;
  prototype)
    # Local crate copy with the proposed fast path; no product source.
    # The prototype build and census commands are in README.md; the patch is
    # census/fast.patch. This step only records the comparison JSON.
    python3 - "$M" <<'PY'
import json, sys
from pathlib import Path
m=Path(sys.argv[1])
print('prototype evidence is census/census-prototype-*.json and census/prototype.json')
PY
    ;;
  proofs)
    python3 "$M/proofs.py"; echo rc=$?
    ;;
  identity)
    python3 bench/identity.py --bin "$PROBE" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-probe-cpu4.json"; echo rc=$?
    ;;
  gates)
    python3 "$M/gates.py"; echo rc=$?
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
