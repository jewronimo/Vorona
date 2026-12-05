"""Reproduce Rust-only joint research from preserved layer acceptance artifacts."""
import subprocess,pathlib,json,concurrent.futures,time
out=pathlib.Path('runs/logs/joint-balance');source=pathlib.Path('../corner-joints/runs/logs/acceptance-20261201T023722Z-37407')
out.mkdir(parents=True,exist_ok=True)
import hashlib
manifest=[]
for f in sorted(source.glob('a06-*-s1.json')):
 if any(k in f.name for k in ['-smooth-','-symmetric-']):
  manifest.append({'source':str(f),'sha256':hashlib.sha256(f.read_bytes()).hexdigest(),'output':str(out/(f.stem+'-baseline.json'))})
if len(manifest)!=14:raise RuntimeError('Expected exact 14 archived accepted baseline cases')
json.dump(manifest,open(out/'baseline-manifest.json','w'),indent=2)
for shape in ['cylinder','cone_9_to_6','flare','vase_bulge']:
 mode='symmetric'if shape=='cylinder'else'smooth'
 inp=json.load(open(source/f'{shape}-constant-d{0.25 if shape=="cylinder" else 0.0}-input.json'))
 inp['params']=json.load(open(source/f'a06-{shape}-constant-{mode}-s1.json'))['params']
 json.dump(inp,open(out/f'{shape}-input.json','w'))
prefix=['docker','exec','-w','/src/runs/worktrees/joint-balance/core','Vorona-dev']
def pair(shape):
 mode='symmetric'if shape=='cylinder'else'smooth';stem=f'a06-{shape}-constant-{mode}-s1';cmd=prefix+['timeout','240','/tmp/vstone-joint-balance-target/release/examples/joint_balance_pair','../'+str(out/f'{shape}-input.json'),'../'+str(source/f'{stem}.json')];started=time.time()
 with open(out/f'{shape}-pair.json','w')as stdout,open(out/f'{shape}-pair.stderr','w')as stderr:r=subprocess.run(cmd,stdout=stdout,stderr=stderr)
 status={'exit_code':r.returncode,'seconds':time.time()-started,'command':cmd};json.dump(status,open(out/f'{shape}-pair-status.json','w'),indent=2);print(shape,status,flush=True)
with concurrent.futures.ThreadPoolExecutor(max_workers=4)as pool:list(pool.map(pair,['cylinder','cone_9_to_6','flare','vase_bulge']))
for j in json.load(open(out/'baseline-manifest.json')):
 for mode in ['baseline','bisector']:
  target=pathlib.Path(j['output'].replace('-baseline.json',f'-{mode}.json'))
  if mode=='bisector'and not any(k in target.name for k in ['cylinder-constant-symmetric','cone_9_to_6-constant-smooth','flare-constant-smooth','vase_bulge-constant-smooth']):continue
  with open(target,'w')as h:subprocess.run(prefix+['/tmp/vstone-joint-balance-target/release/examples/joint_balance','../'+j['source'],mode],stdout=h,check=True)
