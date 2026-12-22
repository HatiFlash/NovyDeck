"""Bande-son originale du trailer (120 BPM, fa mineur), synthétisée avec numpy. python3 music.py out/music.wav"""
import sys, wave, numpy as np
SR=48000; DUR=72.0; N=int(SR*DUR); rng=np.random.default_rng(4)
bus={k:np.zeros((2,N+SR*4)) for k in('drum','bass','mus','fx')}; send=np.zeros((2,N+SR*4))
f=lambda m:440*2**((m-69)/12)
T=lambda d:np.arange(int(SR*d))/SR
def filt(x,lo=0,hi=1e9,o=4):
    n=len(x);X=np.fft.rfft(x,n+4096);q=np.fft.rfftfreq(n+4096,1/SR);H=1/np.sqrt(1+(q/hi)**(2*o))
    if lo: H=H*(1/np.sqrt(1+(lo/np.maximum(q,1e-3))**(2*o)))
    return np.fft.irfft(X*H,n+4096)[:n]
CL=[(52.72,53.52),(54.6,55.48)] # prise et dépose des 2 glisser-déposer du clip
OFF=0.0 # décalage de la section en cours (voir EDL dans src/main.js)
def put(b,t,x,g=1,pan=0,rev=0):
    i=int(round((t+OFF)*SR)); x=np.atleast_2d(x); 
    if x.shape[0]==1: x=np.vstack([x*np.cos((pan+1)*np.pi/4),x*np.sin((pan+1)*np.pi/4)])*1.2
    j=max(0,-i); i=max(0,i); n=min(x.shape[1]-j,bus[b].shape[1]-i); bus[b][:,i:i+n]+=x[:,j:j+n]*g
    if rev: send[:,i:i+n]+=x[:,j:j+n]*g*rev
def fade(x,a=.002,r=.01):
    n=len(x);A=int(a*SR);R=int(r*SR);x=x.copy();x[:A]*=np.linspace(0,1,A);x[n-R:]*=np.linspace(1,0,R);return x
def saw(fr,t,ph=0): 
    y=np.zeros_like(t)
    for k in range(1,int(min(40,16000/fr))+1): y+=np.sin(2*np.pi*k*(fr*t+ph))/k
    return y*.6
def kick(g=1):
    t=T(.42);return np.tanh((np.sin(2*np.pi*(47*t+ 26*(1-np.exp(-t*34))/8.5))*np.exp(-t*8.5)+.35*filt(rng.normal(size=len(t)),2500)*np.exp(-t*260))*1.7)*g
def clap():
    t=T(.35);e=sum(np.where(t>=d,np.exp(-(t-d)*k),0) for d,k in((0,170),(.011,170),(.023,16)));return filt(rng.normal(size=len(t)),900,7500,2)*e*.55
def hat(l=.05):
    t=T(l*4);return filt(rng.normal(size=len(t)),7800,16000,3)*np.exp(-t/l*1.6)
def thock(p=0,g=1): # clic de touche mécanique : contact, corps, retour
    t=T(.22);a=filt(rng.normal(size=len(t)),1800,9000,2)*np.exp(-t*240)*.9
    b=(np.sin(2*np.pi*(185*2**(p/12))*t)*np.exp(-t*42)+.5*np.sin(2*np.pi*(430*2**(p/12))*t)*np.exp(-t*75))
    i=int(.085*SR);r=np.zeros_like(t);r[i:]=(filt(rng.normal(size=len(t)),2600,11000,2)*np.exp(-t*330))[:len(t)-i]*.42
    return (a+b*.8+r)*g
def boom(l=2.6):
    t=T(l);return np.tanh((np.sin(2*np.pi*(34*t+ 60*(1-np.exp(-t*12))/12))*np.exp(-t*1.9)+.5*filt(rng.normal(size=len(t)),60,900,2)*np.exp(-t*7))*1.5)
def crash(l=2.4):
    t=T(l);return np.vstack([filt(rng.normal(size=len(t)),3500,14000,2)*np.exp(-t*2.3) for _ in'LR'])*.32
def sweep(l,up=True,lo=300,hi=9000):
    t=T(l);x=rng.normal(size=len(t));y=np.zeros_like(t);B=9
    fs=np.geomspace(lo,hi,B);pos=(t/l if up else 1-t/l)*(B-1)
    for i,c in enumerate(fs): y+=filt(x,c*.7,c*1.4,2)*np.clip(1-abs(pos-i)*.7,0,1)
    return y
def whoosh(l=.42): 
    y=sweep(l,True,500,6000);k=len(y);e=np.sin(np.pi*np.linspace(0,1,k)**1.6)**2;return np.vstack([y*e*np.linspace(1,.3,k),y*e*np.linspace(.3,1,k)])
def pluck(m,l=.7,br=1):
    t=T(l);fr=f(m);y=sum(np.sin(2*np.pi*fr*k*t+k)*np.exp(-t*(5+3.2*k/br))/k**1.15 for k in range(1,12) if fr*k<15000);return fade(y*.5)
def bell(m,l=1.4):
    t=T(l);fr=f(m);return fade((np.sin(2*np.pi*fr*t+1.6*np.exp(-t*6)*np.sin(2*np.pi*fr*2.0*t))*np.exp(-t*4))*.5)
def pad(ms,l,cut=1800,a=.4,r=.6):
    t=T(l);o=[]
    for ch in(0,1):
        y=sum(saw(f(m)*2**(d/1200),t,rng.random()) for m in ms for d in((-9,2,11) if ch==0 else(-11,-2,9)));o.append(fade(filt(y,140,cut,2),a,r))
    return np.vstack(o)/len(ms)/2.2
def stab(ms,l=.5,cut=4200):
    x=pad(ms,l,cut,.003,.05);return x*np.exp(-T(l)*5.5)[:x.shape[1]]*1.7
def bassn(m,l,cut=700):
    t=T(l);return fade(np.tanh((np.sin(2*np.pi*f(m)*t)*.9+.55*filt(saw(f(m),t)+saw(f(m)*1.006,t),0,cut,2))*1.3),.004,.03)*.75
prog=[(29,[56,60,65,68]),(25,[56,61,65,68]),(32,[56,60,63,68]),(27,[55,58,63,70])]
ch=lambda t:prog[int((t-4)//2)%4]
kicks=[]
def K(t,g=1): kicks.append((t+OFF,g));put('drum',t,kick(),.62*g)
# 0-4 tension
t=T(4);dr=(np.sin(2*np.pi*f(29)*t)+.4*np.sin(2*np.pi*f(41)*t+np.sin(2*np.pi*.4*t)))*np.linspace(0,1,len(t))**1.3
put('bass',0,fade(dr,.5,.06),.17); put('mus',0,pad([53,60,63,67],3.92,700,1.6,.04),.26,rev=.4)
for i,m in enumerate([72,77,75,79]): put('mus',.9+i*.5,bell(m,1.6),.11,(-1)**i*.5,rev=.8)
put('fx',2.93,thock(-3),.32,rev=.3); r=sweep(1.92,True,250,10000);put('fx',2,r*np.linspace(0,1,len(r))**2.4,.55,rev=.2)
# impacts
def hit(t,g=1): put('drum',t,boom(),.6*g);put('fx',t,crash(),.6*g,rev=.25)
hit(4);put('fx',3.93,thock(0),1.0,rev=.35)
# 4-8 demi-temps
for t0 in(4,5.75,6,7.75):K(t0,.9)
for t0 in(5,7):put('drum',t0,clap(),.5,rev=.35)
for i in range(16):put('drum',4+i*.25,hat(.03),.10 if i%2 else .16,.3)
for a,j in[(5,7),(5.5,3),(6,9),(6.5,2),(6.75,5),(7,0),(7.25,7),(7.5,4)]:put('fx',a-.07,thock(j-4),.34,(j-4)/8,rev=.2)
# plein groove
def groove(a,b,claps=True,full=True):
    for i in range(int(round((b-a)*2))):
        t0=a+i*.5;K(t0)
        if claps and i%2:put('drum',t0,clap(),.52,rev=.18)
        put('drum',t0+.25,hat(.075),.34,.15)
        if full:
            for k in(.125,.375):put('drum',t0+k,hat(.022),.17,-.35)
def harm(a,b,cut,g,ar=True,bs=True):
    t0=a
    while t0<b-.01:
        root,c=ch(t0);l=min(2,b-t0);put('mus',t0,pad(c,l+.05,cut,.02,.08),g,rev=.25)
        if bs:
            for i in range(int(l*4)):put('bass',t0+i*.25,bassn(root+(12 if i%4==3 else 0),.23),.42)
        if ar:
            pat=[0,2,1,3,2,1,3,2]
            for i in range(int(l*8)):
                if i%8 in(0,2,3,5,6):put('mus',t0+i*.125,pluck(c[pat[i%8]]+12,.45,1.6),.20,np.sin(i*1.7)*.6,rev=.35)
        t0+=2
harm(4,8,1500,.40,True,False)
# 8-14 tous les decks : une marque par seconde, puis le groupe
def kitlight(a,b):
    for i in range(int(round((b-a)*2))):
        t0=a+i*.5;K(t0,.95)
        if i%2:put('drum',t0,clap(),.42,rev=.25)
        for k in(.125,.25,.375):put('drum',t0+k,hat(.03),.2 if k==.25 else .1,.3)
hit(8,.55);kitlight(8,12);harm(8,12,2000,.38)
for i in range(4):
    t0=8+i;put('mus',t0,stab([m+12 for m in ch(t0)[1]],.6),.5,rev=.45)
    if i:put('fx',t0-.27,whoosh(),.6)
    for j in range(4):put('fx',t0+.12+j*.07,thock(j*2+i),.26,(j-1.5)*.4,rev=.2)
for i in range(2):put('bass',4+i*2,bassn(prog[i][0],1.9,420),.36)
# 12-20 toute la gamme : survol qui monte, puis recul et impact à 16
put('fx',11.72,whoosh(.45),.7);kitlight(12,15.5);harm(12,16,2400,.40)
for i in range(29):
    x=i/28;t0=12.1+3.55*(1-(1-x)**.62)
    put('fx',t0,thock(-4+x*12),.30,np.sin(i*1.3)*.7,rev=.2)
    if i%2==0:put('mus',t0,pluck([65,68,70,72,75,77,80,82,84,87,89,92,94,96,99][i//2],.4,1.8),.26,np.cos(i)*.6,rev=.45)
for i in range(3):put('fx',12.7+i*1.0,whoosh(.6),.42)
r=sweep(1.6,True,250,10000);put('fx',14.35,r*np.linspace(0,1,len(r))**2.2,.6)
for i in range(4):put('drum',15.5+i*.125,clap()[:int(.11*SR)],.16+.07*i,rev=.1)
hit(16,.85);groove(16,20);harm(16,20,3200,.46)
for i in range(9):put('mus',16.25+i*.125,bell([65,68,72,75,77,80,84,87,89][i]+12,1.3),.22,-.7+.17*i,rev=.8);put('fx',16.25+i*.125,thock(i-3),.3,-.7+.17*i,rev=.2)
put('fx',19.6,whoosh(.42),.75)
# 22-28 + et − : 2 touches, fusion à 24, maintien, inversion, maintien
hit(22,.5);groove(22,24,full=False);groove(24,28);harm(22,28,2600,.40)
put('fx',21.75,whoosh(.35),.5)
put('fx',22.68,thock(3),.95,.4,rev=.25);put('fx',23.03,thock(-4),.95,-.3,rev=.25);put('fx',23.5,whoosh(.5),.8);hit(24,.55);put('fx',23.95,thock(-6),1,rev=.3);put('mus',24,stab([m+12 for m in ch(24)[1]],.6),.5,rev=.5)
for a,ms in((24.5,[65,68,70,72,75,77,80,84]),(26.5,[84,80,77,75,72,70,68,65])):
    put('fx',a-.07,thock(0),1.0,.4,rev=.25)
    for i,m in enumerate(ms):put('mus',a+i*.125,pluck(m+12,.4,2.4),.40,.2,rev=.4)
    put('fx',a+1.0,thock(6),.4,.4)
put('fx',25.93,thock(4),1.0,.4,rev=.25);put('mus',26,bell(87,1),.4,.3,rev=.6)
# 28-32 court ou long
put('fx',27.72,whoosh(.4),.7);hit(28,.45);groove(28,32);harm(28,32,2800,.42)
for a in(28.75,31.25):put('fx',a-.07,thock(2),1.0,.4,rev=.25);put('mus',a,bell(80,1),.32,.3,rev=.6)
put('fx',29.43,thock(-3),1.0,.4,rev=.25);r=sweep(1.05,True,400,7000);put('fx',29.5,r*np.linspace(0,1,len(r))**1.8,.38)
for i in range(8):put('mus',29.5+i*.125,pluck(72+i,.3,2),.22+.02*i,.2,rev=.3)
put('mus',30.55,stab([m+12 for m in ch(30)[1]],.6),.55,rev=.5);put('fx',30.5,whoosh(.4),.6)
for i,m in enumerate([84,87,92]):put('mus',30.55+i*.07,bell(m,1.2),.3,.2,rev=.7)
put('fx',31.72,whoosh(.4),.7)
OFF=24
hit(8,.62);groove(8,13);harm(8,13,2600,.40)
hit(14,.62);groove(14,19,full=False);harm(14,19,1500,.32)
for i in range(6):
    t0=8+i
    if i:put('fx',t0-.27,whoosh(),.55)
    if i<5:
        put('fx',t0+.43,thock(i-2),.95,.4,rev=.25);put('mus',t0+.5,stab([m+12 for m in ch(t0)[1]],.45),.42,rev=.4)
for i in range(8):
    put('drum',13+i*.125,clap()[:int(.11*SR)],.18+.05*i,rev=.1);put('fx',13+i*.125,thock(i*1.5-3),.5,(-1)**i*.5);put('mus',13+i*.125,pluck(65+[0,3,7,10,12,15,19,24][i],.3,2),.36,rev=.3)
r=sweep(1,True,400,9000);put('fx',13,r*np.linspace(0,1,len(r))**2,.45)
# blocs
for i,m in enumerate([65,68,72,75,77]):
    put('fx',14+i*.5-.01,thock(-5+i),.7,-.1+.1*i,rev=.25);put('mus',14+i*.5,bell(m,1),.24,rev=.5)
    put('mus',17+i*.25,bell(m+12,1.2),.34,-.4+.2*i,rev=.7);put('fx',17+i*.25,thock(i),.28)
put('fx',18.62,whoosh(.55),.8)
# assistant : respiration
put('mus',19,pad([53,56,60,63,68],2.1,1000,.15,.2),.36,rev=.5);put('mus',21,pad([49,56,60,65],2,1300,.05,.2),.38,rev=.5);put('mus',23,pad([51,58,63,67],.93,2600,.05,.03),.38,rev=.3)
put('bass',19,bassn(29,1.95,260),.2);put('bass',21,bassn(25,1.95,260),.2);put('bass',23,bassn(27,.9,300),.22)
t0=19.4
while t0<20.55:put('fx',t0,filt(thock(rng.uniform(2,7)),500),.20+.1*rng.random(),rng.uniform(-.3,.3),rev=.12);t0+=rng.uniform(.04,.075)
put('fx',20.72,thock(3),.6,.3,rev=.2);put('fx',20.8,whoosh(.4),.5)
for i,m in enumerate([68,72,75]):put('fx',21+i*.25,thock(-2+i*2),.5,rev=.2);put('mus',21+i*.25,bell(m),.28,rev=.6)
put('fx',22.72,thock(5),.7,rev=.2)
for i,m in enumerate([77,84]):put('mus',22.77+i*.09,bell(m,1.3),.3,.2,rev=.7)
r=sweep(1.08,True,250,10000);put('fx',22.88,r*np.linspace(0,1,len(r))**2.2,.6)
for i in range(6):put('drum',23.25+i*.125,clap()[:int(.1*SR)],.08+.05*i)
OFF=-10
# 20-22 2 états
hit(30,.62);groove(30,32);harm(30,32,3000,.42)
for t0,p,m in((30.5,3,80),(31,-4,72),(31.5,3,84)):
    put('fx',t0-.07,thock(p),1.0,.4,rev=.25);put('mus',t0,bell(m,1.1),.34,.3,rev=.6);put('mus',t0,stab([q+(12 if p>0 else 0) for q in ch(t0)[1]],.4),.34,rev=.4)
OFF=16
# 48-52 profils, médias
hit(32,.55);groove(32,36);harm(32,36,3000,.42)
for i in range(4):
    t0=32+i*.5
    if i:put('fx',t0-.2,whoosh(.3),.4)
    for j in range(5):put('fx',t0+j*.035,thock(j*2),.2,(j-2)*.3,rev=.2)
    put('mus',t0,bell([77,80,84,87][i],1),.3,rev=.6)
put('fx',33.72,whoosh(.4),.7)
put('fx',34.35,whoosh(.5),.4,rev=.2);put('fx',34.83,thock(0),.9,.4,rev=.25);put('fx',35.05,whoosh(.45),.35);put('fx',35.48,thock(4),.9,.4,rev=.25);put('mus',35.55,bell(84,1),.3,rev=.6);put('fx',35.7,whoosh(.4),.7)
# 52-56 l'application : 2 glisser-déposer
OFF=0
hit(52,.5);groove(52,56);harm(52,56,2800,.42)
for a in CL:put('fx',a[0],thock(4),.6,.3,rev=.2);put('fx',a[0]+.12,whoosh(a[1]-a[0]),.3);put('fx',a[1],thock(-2),.95,rev=.3);put('mus',a[1],bell(84,1.2),.36,rev=.7)
put('fx',55.7,whoosh(.4),.7)
OFF=32
hit(24,.6);groove(24,28);harm(24,28,3200,.44)
put('fx',24.93,whoosh(.5),.75);put('fx',25.55,whoosh(.5),.85);hit(26,.4);put('fx',27.65,whoosh(.36),.7)
for i in range(6):put('fx',26.25+i*.125,thock(i-2),.3,(i%3-1)*.5)
OFF=20
# 60-64 mur de fonctionnalités : une tuile par double croche
hit(40,.62);groove(40,43.5);harm(40,44,3400,.44)
sc_=[65,68,70,72,75,77,80,82,84,82,80,84,87,84,87,89]
for i in range(16):put('fx',40+i*.125-.005,thock(i*.6-4),.55,(i%4-1.5)*.45,rev=.2);put('mus',40+i*.125,pluck(sc_[i],.5,2),.32,(i%4-1.5)*.45,rev=.4)
for i in range(7):put('mus',42.2+i*.13,bell([77,80,84,87,89,92,96][i],1.1),.2,-.6+.2*i,rev=.8)
r=sweep(1.5,True,300,10000);put('fx',42.5,r*np.linspace(0,1,len(r))**2.2,.5)
for i in range(4):put('drum',43.5+i*.125,clap()[:int(.11*SR)],.2+.08*i,rev=.1)
OFF=36
# faits
for t0,c in((28,[53,60,65,68]),(28.5,[49,56,61,65]),(29,[56,60,63,72])):
    put('mus',t0,stab([m+k for m in c for k in(0,12)],.5 if t0<29 else .9),.75,rev=.45);K(t0,1.05);put('drum',t0,clap(),.6,rev=.3);put('bass',t0,bassn(c[0]-24 if c[0]>50 else c[0]-12,.42),.6)
# logo
for i,m in enumerate([65,68,72,75,77,80]):put('fx',30.5+i*.25-.005,thock(i-3),.85,(i%3-1)*.4,rev=.35);put('mus',30.5+i*.25,bell(m,1.6),.34,(i%3-1)*.4,rev=.7)
r=sweep(1.95,True,200,9000);put('fx',30,r*np.linspace(0,1,len(r))**2.6,.6);put('bass',30,bassn(27,1.93,300)*np.linspace(0,1,int(1.93*SR)),.5)
hit(32,1.05);put('drum',32,kick(),.7);put('fx',31.93,thock(0),.6)
put('mus',32,pad([44,56,60,63,67,72],4,2600,.004,2.6),1.0,rev=.6);put('bass',32,bassn(32,3.6,300)*np.exp(-T(3.6)*.9),.75)
for i,m in enumerate([72,75,80,84,87]):put('mus',32.02+i*.125,bell(m,2.4),.26,-.6+.3*i,rev=.9)
OFF=0
# mix
n=N+SR*4;sc=np.ones(n)
for t0,g in kicks:
    i=int(t0*SR);e=1-.72*g*np.exp(-np.arange(int(.4*SR))/SR*11);sc[i:i+len(e)]=np.minimum(sc[i:i+len(e)],e)
bus['mus']*=sc;bus['bass']*=sc
ir=T(2.4);L=2**int(np.ceil(np.log2(n+len(ir))));wet=[]
for c in(0,1):
    h=filt(rng.normal(size=len(ir)),250,6500,1)*np.exp(-ir*2.9);h[:int(.012*SR)]=0;h/=np.sqrt((h**2).sum());wet.append(np.fft.irfft(np.fft.rfft(send[c],L)*np.fft.rfft(h,L),L)[:n])
wet=np.array(wet)*(.4+.6*sc)
mix=bus['drum']*.95+bus['bass']*.62+bus['mus']*.95+bus['fx']*.8+wet*.55
# silence juste avant l'impact
g=np.ones(n)
for a,b in((3.86,3.925),(67.86,67.925)):g[int(a*SR):int(b*SR)]*=.12
g=np.convolve(g,np.ones(400)/400,'same');mix=(mix*g)[:,:N]
mix=np.tanh(mix/np.percentile(abs(mix),99.9)*1.05);k=int(1.0*SR);mix[:,-k:]*=np.linspace(1,0,k)**1.5
mix*=.92/abs(mix).max()
w=wave.open(sys.argv[1],'wb');w.setnchannels(2);w.setsampwidth(2);w.setframerate(SR);w.writeframes((mix.T*32767).astype('<i2').tobytes());w.close()
