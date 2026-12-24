import subprocess,sys,collections
vs=sys.argv[1].split(','); rounds=int(sys.argv[2]); secs=sys.argv[3]; files=sys.argv[4:]
b={}; H=collections.defaultdict(set); N=[]
for r in range(rounds):
    for v in (vs if r%2==0 else vs[::-1]):
        for l in subprocess.run([f'linux-bench/x_{v}/target/release/x',secs]+files,capture_output=True,text=True).stdout.splitlines():
            f,p,w,h=l.split('\t'); H[f].add(h); N.append(f) if f not in N else 0; q=b.get((f,v),[1e18,1e18]); b[f,v]=[min(q[0],float(p)),min(q[1],float(w))]
print(f"{'file':30}{'parse us':>10}"+''.join(f'{v:>8}' for v in vs[1:])+f"{'walk us':>10}"+''.join(f'{v:>8}' for v in vs[1:]))
for f in N: print(f'{f[:29]:30}'+''.join(f'{b[f,vs[0]][i]:10.1f}'+''.join(f'{100*(b[f,v][i]/b[f,vs[0]][i]-1):+7.1f}%' for v in vs[1:]) for i in (0,1)),'' if len(H[f])==1 else 'OUTPUT DIFFERS')
