import sys
class F:
    def __init__(s,p): s.p=p; s.t=open(p).read()
    def r(s,a,b,n=1):
        c=s.t.count(a)
        if c!=n: print("MISS",s.p.split('/')[-1],c,repr(a[:90])); s.bad=1; return
        s.t=s.t.replace(a,b)
    def fn(s,start,end,new):
        # replace from marker start up to (not incl) marker end
        i=s.t.find(start); 
        if i<0 or s.t.count(start)!=1: print("MISSFN",s.t.count(start),repr(start[:80])); return
        j=s.t.find(end,i+len(start))
        if j<0: print("MISSEND",repr(end[:80])); return
        s.t=s.t[:i]+new+s.t[j:]
    def w(s): open(s.p,'w').write(s.t)
