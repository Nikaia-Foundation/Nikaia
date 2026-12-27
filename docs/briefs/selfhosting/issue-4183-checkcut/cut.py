import re,subprocess,sys
R='/home/user/Nikaia/crates/nikaia'
ST='nikaia_compiler::check_state::'; FA='nikaia_compiler::check_facts::'; WA='nikaia_compiler::check_walked::'
M={'Finding':ST+'CheckFinding','Severity':ST+'CheckSeverity','Label':ST+'CheckLabel','MethodCalls':ST+'CheckMethodCalls','StoredCode':ST+'CheckStoredCode','CallsInATask':ST+'CheckCallsInATask',
'CheckFacts':FA+'CheckFacts','Claim':FA+'FactClaim','KeyForm':FA+'FactKeyForm','Narrowing':FA+'FactNarrowing','PausingEntry':FA+'FactPausing','Viewed':FA+'FactViewed','Wrap':FA+'FactWrap','MultiLock':WA+'CheckMultiLock'}
files=subprocess.check_output(['grep','-rlE',r'\bcheck::|CodeOps|code_str','--include=*.rs','--exclude-dir=lowered',R+'/src',R+'/tests'],text=True).split()
for f in files:
    if '/src/check/' in f or f.endswith('testing.rs'): continue
    s=o=open(f).read()
    test='/tests/' in f
    def grouped(m):
        ind,vis,base,names=m.group(1),m.group(2) or '',m.group(3),[x.strip() for x in m.group(4).split(',') if x.strip()]
        out=[]
        rest=[n for n in names if n not in M and n!='CodeOps']
        if rest==['self']: out.append(f'{ind}{vis}use {base[:-2]};')
        elif len(rest)==1: out.append(f'{ind}{vis}use {base}{rest[0]};')
        elif rest: out.append(f'{ind}{vis}use {base}{{{", ".join(rest)}}};')
        for n in names:
            if n in M:
                t=M[n]; out.append(f'{ind}{vis}use {t}'+('' if t.endswith('::'+n) else f' as {n}')+';')
        return '\n'.join(out)
    s=re.sub(r'(?m)^([ \t]*)(pub )?use ((?:crate|nikaia)::(?:testing::)?check::)\{([^}]*)\};',grouped,s)
    s=re.sub(r'(?m)^([ \t]*)(pub )?use ((?:crate|nikaia)::(?:testing::)?check::)(\w+);',lambda m: grouped(m) if (m.group(4) in M or m.group(4)=='CodeOps') else m.group(0),s)
    for n,t in M.items():
        s=re.sub(r'(?<![\w:])(?:(?:crate|nikaia)::(?:testing::)?)?check::'+n+r'\b',t,s)
    s=re.sub(r'\.code_str\(\)','.code',s)
    s=re.sub(r'\b((?:(?:crate|nikaia)::(?:testing::)?)?(?:check::)?Newly)::default\(\)',r'\1::new()',s)
    s=re.sub(r'\b((?:(?:crate|nikaia)::(?:testing::)?)?(?:check::)?Checked)::default\(\)',r'\1::empty()',s)
    if s!=o: open(f,'w').write(s)
