# Faces automatiques monochromes du catalogue, redessinées en 504 px (tournage seulement).
import sys,math,os
from PIL import Image,ImageDraw
res=sys.argv[1]+'/animated-icons/';N=504;Q=4;W=N*Q;k=W/100;WH=(250,251,253)
def bg():
    g=Image.new('RGB',(1,W))
    for y in range(W):t=y/W;g.putpixel((0,y),tuple(round(a+(b-a)*t) for a,b in zip((22,29,42),(12,17,26))))
    return g.resize((W,W))
def dots(d,P,w,c=WH):
    P=[(x*k,y*k) for x,y in P];w*=k;d.line(P,fill=c,width=int(w))
    for x,y in P:d.ellipse([x-w/2,y-w/2,x+w/2,y+w/2],fill=c)
def out(im,p):
    os.makedirs(os.path.dirname(res+p),exist_ok=True);im.resize((N,N),Image.LANCZOS).save(res+p)
for n in (0,25,50,75,100):
    im=bg();d=ImageDraw.Draw(im);a=lambda e:[(50+41*math.sin(math.radians(x)),50-41*math.cos(math.radians(x))) for x in range(0,int(e)+1,2)]
    dots(d,a(360),5.5,(58,65,80))
    if n:dots(d,a(n*3.6),5.5)
    dots(d,[(27,43),(37,43),(50,31),(50,69),(37,57),(27,57),(27,43)],4.6)
    for R in ([] if n==0 else [10] if n==25 else [10,19]):dots(d,[(50+R*math.cos(math.radians(t)),50+R*math.sin(math.radians(t))) for t in range(-45,46,3)],4.6)
    out(im,f'audio/master-speaker-ring/rest-{n}.png')
im=bg();dots(ImageDraw.Draw(im),[(29,22),(29,78),(76,50),(29,22)],7.5);out(im,'media/play-pause/rest-lecture.png')
im=bg();d=ImageDraw.Draw(im);dots(d,[(26,22),(26,78),(70,50),(26,22)],7.5);dots(d,[(77,22),(77,78)],7.5);out(im,'media/next/rest-actif.png')
