#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 191 com PIL (offline)."""
import os
from PIL import Image, ImageDraw, ImageFont
RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def fonte(tam, bold=False):
    nome = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/truetype/liberation/"):
        p = base + nome
        if os.path.exists(p): return ImageFont.truetype(p, tam)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
ACENTO, ACENTO2 = hx("#f2c94c"), hx("#ffd970")
FUNDO, CARTAO, TEXTO, SUAVE = (7,12,22), (17,26,42), (238,245,255), (150,168,190)
BARRAS = [('lances iniciais', 100, '#f2c94c'), ('material', 78, '#d4a017'), ('peças', 64, '#ffe9b0')]
def fundo(d,W,H):
    for y in range(H):
        t=y/H; d.line([(0,y),(W,y)], fill=(int(7+10*t),int(12+14*t),int(22+26*t)))
    d.ellipse([W-420,-260,W+180,340], fill=(14,32,54))
    d.ellipse([-220,H-320,320,H+220], fill=(10,26,40))
def cartao(d,xy,r=26):
    d.rounded_rectangle(xy,radius=r,fill=CARTAO,outline=(52,74,104),width=2)
def pilula(d,x,y,texto,cor):
    w=int(d.textlength(texto,font=fonte(19,True)))+44
    d.rounded_rectangle([x,y,x+w,y+42],radius=21,fill=(13,24,40),outline=cor,width=2)
    d.text((x+22,y+9),texto,font=fonte(19,True),fill=cor); return x+w+16
def motivo(d,prog):
    m="tabuleiro"
    if m=="termometro":
        x,y=1010,210; d.rounded_rectangle([x,y,x+74,y+430],radius=37,fill=(13,24,40),outline=ACENTO,width=3)
        alt=int(360*prog); d.rounded_rectangle([x+16,y+430-alt,x+58,y+430],radius=21,fill=ACENTO)
        d.ellipse([x-22,y+400,x+96,y+518],fill=ACENTO)
        for i in range(6): d.line([(x+86,y+40+i*66),(x+122,y+40+i*66)],fill=SUAVE,width=3)
        d.text((x-70,y+540),"29,4 °C",font=fonte(44,True),fill=TEXTO)
    elif m=="lixeiras":
        cores=[(59,130,246),(239,68,68),(34,197,94),(234,179,8),(168,85,247)]
        rotulos=["papel","plástico","vidro","metal","orgânico"]
        for i,(c,r) in enumerate(zip(cores,rotulos)):
            x=700+i*108; alt=int((150+38*((i*37)%5))*prog)
            d.rounded_rectangle([x,560-alt,x+88,560],radius=16,fill=c)
            d.rectangle([x-6,548-alt,x+94,566-alt],fill=(230,238,248))
            d.text((x+44,578),r,font=fonte(16,True),fill=SUAVE,anchor="ma")
    elif m=="pegadas":
        d.ellipse([1060,120,1180,240],fill=(240,248,255)); d.ellipse([1104,104,1210,224],fill=(11,20,36))
        for i in range(7):
            x,y=760+i*62,620-i*58; s=1 if i%2==0 else -1
            d.ellipse([x,y,x+34,y+26],fill=ACENTO)
            for dx in (-16,0,16,30): d.ellipse([x+dx,y-20,x+dx+13,y-6],fill=ACENTO)
    elif m=="tabuleiro":
        x0,y0,c=760,190,58
        for f in range(8):
            for r in range(8):
                cor=(238,220,180) if (f+r)%2==0 else (52,40,28)
                if (f,r)==(4,3): cor=ACENTO
                d.rectangle([x0+f*c,y0+r*c,x0+(f+1)*c,y0+(r+1)*c],fill=cor)
        pecas=[(4,6,"♞"),(3,7,"♕"),(4,0,"♚"),(0,0,"♜"),(7,7,"♔")]
        for f,r,p in pecas: d.text((x0+f*c+c//2,y0+r*c+4),p,font=fonte(42,True),fill=(20,16,10),anchor="ma")
def quadro(prog):
    W,H=1280,800; img=Image.new("RGB",(W,H),FUNDO); d=ImageDraw.Draw(img); fundo(d,W,H)
    d.text((64,52),"ARA 191",font=fonte(26,True),fill=ACENTO)
    d.text((64,92),"Xadrez Essencial",font=fonte(52,True),fill=TEXTO)
    d.text((64,158),"regras, táticas e primeiros finais",font=fonte(24),fill=SUAVE)
    x=64
    for t in ("Visão geral","Analisar","Aprender"): x=pilula(d,x,212,t,ACENTO)
    cartao(d,[64,290,640,520])
    d.text((100,322),"MATE EM 1 NO PUZZLE",font=fonte(22,True),fill=SUAVE)
    d.text((100,356),"a1–a8",font=fonte(92,True),fill=ACENTO2)
    d.text((100,468),"127.0.0.1:1910 · local e privado",font=fonte(21),fill=SUAVE)
    cartao(d,[64,548,640,736])
    for i,(rot,val,cor) in enumerate(BARRAS):
        y=584+i*48; d.text((100,y),rot,font=fonte(19,True),fill=TEXTO)
        d.rounded_rectangle([250,y+2,580,y+24],radius=11,fill=(24,38,58))
        d.rounded_rectangle([250,y+2,250+int(330*val/100*prog),y+24],radius=11,fill=hx(cor))
    motivo(d,prog)
    return img
def main():
    os.makedirs(os.path.join(RAIZ,"assets"),exist_ok=True)
    quadro(1.0).save(os.path.join(RAIZ,"assets","print.png"))
    frames=[quadro(0.12+0.88*(i/13)) for i in range(14)]+[quadro(1.0)]*4
    frames[0].save(os.path.join(RAIZ,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
    print("assets gerados: print.png, demo.gif")
if __name__=="__main__": main()
