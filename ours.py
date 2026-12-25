import sys,re
for f in sys.argv[1:]:
    s=open(f).read()
    n=re.sub(r'<<<<<<< [^\n]*\n(.*?)=======\n.*?>>>>>>> [^\n]*\n',r'\1',s,flags=re.S)
    open(f,'w').write(n)
