/* devinim.js — sitenin hareketi: canlı çini duvarı, cümle dizimi, kaydırmayla çizilen
   Selçuklu yıldızı ve baklava biçimli belirme. Hareketi azalt tercihinde duvar tek
   durağan kare çizer, içerik doğrudan görünür. WebGL yoksa CSS deseni kalır. */
(() => {
  'use strict';

  const sakin = matchMedia('(prefers-reduced-motion: reduce)').matches;

  /* ---------- Çini duvarı ----------
     Sekizgen + baklava döşemesi; her sekizgende sekiz köşeli yıldız. Desen parça
     gölgelendiricide hesaplanır: önce altın çizgiler, sonra sırlı karolar gelir. */

  const KOSE = 'attribute vec2 k;void main(){gl_Position=vec4(k,0.,1.);}';
  const SIR = `
#extension GL_OES_standard_derivatives : enable
precision highp float;
uniform vec2 boyut; uniform float an; uniform vec2 merkez; uniform float olcek;
uniform vec3 isik; uniform vec3 dalga[4]; uniform float perde; uniform float dikey;
float rast(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float puruz(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
  return mix(mix(rast(i),rast(i+vec2(1,0)),f.x),mix(rast(i+vec2(0,1)),rast(i+vec2(1,1)),f.x),f.y);}
float yildiz(vec2 a,float s){return min(max(a.x,a.y),(a.x+a.y)*.70711)-s;}
float kenarBul(vec2 q){
  vec2 a=abs(q-floor(q+.5));
  float sek=max(max(a.x,a.y),(a.x+a.y)*.70711)-.5;
  if(sek>0.){vec2 b=abs(q-floor(q)-.5);float k=.20711-(b.x+b.y)*.70711;return min(k,abs(k-.085));}
  float dis=yildiz(a,.35355); if(dis>0.) return min(dis,-sek);
  float ic=yildiz(a,.225),oz=yildiz(a,.085);
  return ic>0.?min(-dis,ic):oz>0.?min(-ic,oz):-oz;
}
void main(){
  vec2 p=(gl_FragCoord.xy-merkez)/olcek;
  float r=length(p);
  vec2 q=p*(1.+.010*r*r);
  float don=an*.012, cs=cos(don), sn=sin(don);
  q=mat2(cs,-sn,sn,cs)*q;

  vec2 hucre=floor(q+.5), l=q-hucre, a=abs(l);
  float sek=max(max(a.x,a.y),(a.x+a.y)*.70711)-.5;
  float kenar, bolge, altinCizgi=1.; vec2 kimlik;
  if(sek>0.){
    vec2 c=floor(q)+.5; vec2 b=abs(q-c);
    kenar=.20711-(b.x+b.y)*.70711; bolge=3.; kimlik=c+71.;
    float ic=abs(kenar-.085); altinCizgi=ic; if(kenar>.085){bolge=4.;} kenar=min(kenar,ic);
  } else {
    float dis=yildiz(a,.35355);
    if(dis>0.){
      float dilim=floor((atan(l.y,l.x)+.3927)/.7854);
      kenar=min(dis,-sek); bolge=0.; kimlik=hucre*9.+vec2(dilim,dilim*1.7);
    } else {
      float ic=yildiz(a,.225), oz=yildiz(a,.085);
      kimlik=hucre+13.;
      if(ic>0.){bolge=1.;kenar=min(-dis,ic);}
      else if(oz>0.){bolge=2.;kenar=min(-ic,oz);}
      else{bolge=4.;kenar=-oz;}
      altinCizgi=min(-dis,abs(ic));
    }
    altinCizgi=min(altinCizgi,abs(dis));
  }

  float px=fwidth(q.x)+fwidth(q.y); px=clamp(px*.55,.002,.03);
  float h=rast(kimlik), h2=rast(kimlik+7.7);
  vec3 renk;
  if(bolge<.5) renk=mix(vec3(.035,.115,.125),vec3(.050,.175,.185),h);
  else if(bolge<1.5) renk=mix(vec3(.035,.360,.350),vec3(.085,.510,.480),h);
  else if(bolge<2.5) renk=mix(vec3(.840,.790,.660),vec3(.930,.890,.780),h);
  else if(bolge<3.5) renk=mix(vec3(.085,.215,.400),vec3(.120,.290,.500),h);
  else renk=mix(vec3(.700,.500,.230),vec3(.820,.620,.310),h);
  renk*=.86+.28*puruz(q*7.+h*30.);

  vec2 egim=vec2(kenarBul(q+vec2(.006,0.))-kenarBul(q-vec2(.006,0.)),kenarBul(q+vec2(0.,.006))-kenarBul(q-vec2(0.,.006)))/.012;
  egim=egim*mat2(cs,-sn,sn,cs);
  float pah=1.-smoothstep(.004,.030,kenar);
  vec3 n=normalize(vec3(-egim*pah*.30+(vec2(h,h2)-.5)*.30+(vec2(puruz(q*4.),puruz(q*4.+9.))-.5)*.13,1.));

  float parla=0.;
  for(int i=0;i<4;i++){
    float gec=an-dalga[i].z; if(dalga[i].z<0.||gec<0.||gec>4.) continue;
    float u=distance(gl_FragCoord.xy,dalga[i].xy)/olcek-gec*3.1;
    parla+=exp(-u*u*3.2)*exp(-gec*.85);
  }
  vec3 L=normalize(vec3((isik.xy-gl_FragCoord.xy)/olcek,isik.z));
  float uzak=1./(1.+.10*dot(isik.xy-gl_FragCoord.xy,isik.xy-gl_FragCoord.xy)/(olcek*olcek));
  float yay=max(dot(n,L),0.);
  float ayna=pow(max(dot(n,normalize(L+vec3(0,0,1))),0.),70.);
  vec3 sir=renk*(.34+.95*yay*uzak)+vec3(1.,.93,.78)*ayna*uzak*.55;
  sir+=renk*parla*1.5+vec3(1.,.82,.5)*parla*.10;

  float derz=smoothstep(.010-px,.010+px,kenar);
  vec3 zemin=vec3(.022,.075,.082);
  vec3 altin=vec3(.80,.62,.34)*(.55+.9*uzak*yay+parla);
  float cizgi=1.-smoothstep(.007,.007+px*1.3,altinCizgi);

  float uz=length(hucre)*.9;
  float cizimAn=smoothstep(0.,.5,an*2.6-r*.42);
  float karoAn=smoothstep(0.,.55,an*1.55-.75-uz*.20-h*.55);
  float parilti=karoAn*(1.-karoAn)*4.;
  vec3 son=mix(zemin,sir,derz*karoAn);
  son=mix(son,altin,cizgi*cizimAn);
  son+=vec3(1.,.88,.62)*parilti*derz*.22;

  vec2 e=gl_FragCoord.xy/boyut;
  float ort=mix(smoothstep(.80,.30,e.x),0.,dikey);
  ort=max(ort,dikey*smoothstep(.20,.62,e.y));
  son=mix(son,vec3(.028,.100,.108),ort*perde);
  son*=.72+.28*smoothstep(0.,.22,e.y);
  gl_FragColor=vec4(son,1.);
}`;

  function duvarKur(tuval) {
    const gl = tuval.getContext('webgl', { alpha: false, antialias: false, powerPreference: 'low-power' });
    if (!gl || !gl.getExtension('OES_standard_derivatives')) return null;
    const derle = (tur, kaynak) => {
      const g = gl.createShader(tur);
      gl.shaderSource(g, kaynak); gl.compileShader(g);
      return g;
    };
    const izlence = gl.createProgram();
    gl.attachShader(izlence, derle(gl.VERTEX_SHADER, KOSE));
    gl.attachShader(izlence, derle(gl.FRAGMENT_SHADER, SIR));
    gl.linkProgram(izlence);
    if (!gl.getProgramParameter(izlence, gl.LINK_STATUS)) return null;
    gl.useProgram(izlence);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.bindAttribLocation(izlence, 0, 'k');
    gl.vertexAttribPointer(gl.getAttribLocation(izlence, 'k'), 2, gl.FLOAT, false, 0, 0);
    const y = ad => gl.getUniformLocation(izlence, ad);
    const yer = { boyut: y('boyut'), an: y('an'), merkez: y('merkez'), olcek: y('olcek'), isik: y('isik'), dalga: y('dalga'), perde: y('perde'), dikey: y('dikey') };

    const ev = tuval.parentElement;
    const ic = !ev.classList.contains('giris');
    const dalgalar = new Float32Array(12).fill(-1);
    let sira = 0, oran = 1, an = 0, onceki = 0, istek = 0, gorunur = true, canliya = 0;
    const isik = { x: 0, y: 0, hx: null, hy: null };

    const boyutla = () => {
      const kutu = ev.getBoundingClientRect();
      oran = Math.min(devicePixelRatio || 1, 1.5);
      tuval.width = Math.max(1, Math.round(kutu.width * oran));
      tuval.height = Math.max(1, Math.round(kutu.height * oran));
      gl.viewport(0, 0, tuval.width, tuval.height);
    };
    const ciz = () => {
      const g = tuval.width, y2 = tuval.height, dikey = g < y2 * 1.05;
      const olcek = dikey ? g * .34 : Math.max(y2 * (ic ? .30 : .27), g * .12);
      const mx = dikey ? g * .62 : g * (ic ? .80 : .74), my = dikey ? y2 * (ic ? .30 : .22) : y2 * .52;
      const gx = mx + Math.cos(an * .22) * g * .20, gy = my + Math.sin(an * .31) * y2 * .34;
      const hx = isik.hx === null ? gx : isik.hx, hy = isik.hy === null ? gy : isik.hy;
      const yumusak = isik.x ? .07 : 1;
      isik.x += (hx - isik.x) * yumusak; isik.y += (hy - isik.y) * yumusak;
      gl.uniform2f(yer.boyut, g, y2); gl.uniform1f(yer.an, an);
      gl.uniform2f(yer.merkez, mx, my); gl.uniform1f(yer.olcek, olcek);
      gl.uniform3f(yer.isik, isik.x, isik.y, .95);
      gl.uniform3fv(yer.dalga, dalgalar);
      gl.uniform1f(yer.perde, .93); gl.uniform1f(yer.dikey, dikey ? 1 : 0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    const kare = simdi => {
      istek = 0;
      if (!gorunur || document.hidden) return;
      const gecen = simdi - onceki;
      /* Olay yokken 30 kare yeter: dönüş çok yavaş. */
      if (gecen >= (an < 5 || simdi < canliya ? 0 : 30)) {
        an += Math.min(gecen, 50) / 1000; onceki = simdi;
        ciz();
      }
      istek = requestAnimationFrame(kare);
    };
    const uyan = () => { if (!sakin && !istek) { onceki = performance.now(); istek = requestAnimationFrame(kare); } };
    const canlan = () => { canliya = performance.now() + 2500; };

    boyutla();
    if (sakin) { an = 30; ciz(); }
    new ResizeObserver(() => { boyutla(); ciz(); }).observe(ev);
    tuval.addEventListener('webglcontextlost', olay => { olay.preventDefault(); gorunur = false; tuval.remove(); });
    tuval.classList.add('hazir');
    if (sakin) return { dalga() {} };

    const nokta = (x, y3) => {
      const kutu = tuval.getBoundingClientRect();
      return [(x - kutu.left) * oran, (kutu.bottom - y3) * oran];
    };
    ev.addEventListener('pointermove', olay => {
      if (olay.pointerType === 'touch') return;
      [isik.hx, isik.hy] = nokta(olay.clientX, olay.clientY); canlan();
    }, { passive: true });
    ev.addEventListener('pointerleave', () => { isik.hx = isik.hy = null; });
    const dalga = (x, y3) => {
      const [a, b] = nokta(x, y3);
      dalgalar.set([a, b, an], sira * 3); sira = (sira + 1) % 4; canlan();
    };
    ev.addEventListener('pointerdown', olay => dalga(olay.clientX, olay.clientY), { passive: true });
    new IntersectionObserver(([g]) => { gorunur = g.isIntersecting; if (gorunur) uyan(); }).observe(ev);
    document.addEventListener('visibilitychange', uyan);
    uyan();
    return { dalga };
  }

  const ev = document.querySelector('.giris, .sayfa-basi');
  let duvar = null;
  if (ev) {
    const tuval = document.createElement('canvas');
    tuval.className = 'cini-duvar';
    tuval.setAttribute('aria-hidden', 'true');
    ev.prepend(tuval);
    try { duvar = duvarKur(tuval); } catch (_) { duvar = null; }
    if (!duvar) tuval.remove();
  }

  /* ---------- Kaydırmayla çizilen Selçuklu yıldızı ----------
     On altı noktalı çemberde sabit adımla çekilen doğrular; ustanın pergel çizimi. */

  const SVG = 'http://www.w3.org/2000/svg';
  document.querySelectorAll('.manifesto-seridi').forEach(serit => {
    const cizim = document.createElementNS(SVG, 'svg');
    cizim.setAttribute('viewBox', '-104 -104 208 208');
    cizim.setAttribute('aria-hidden', 'true');
    cizim.classList.add('pergel');
    const yol = d => {
      const o = document.createElementNS(SVG, 'path');
      o.setAttribute('d', d); o.setAttribute('pathLength', '1');
      cizim.append(o);
    };
    const n = (i, r) => { const t = i * Math.PI / 8; return `${(Math.sin(t) * r).toFixed(2)} ${(-Math.cos(t) * r).toFixed(2)}`; };
    for (const [adim, r] of [[7, 100], [6, 100], [5, 100], [6, 62]]) {
      for (let i = 0; i < 16; i++) yol(`M${n(i, r)}L${n(i + adim, r)}`);
    }
    serit.prepend(cizim);

    const soz = serit.querySelector('blockquote');
    const sozcukler = soz.textContent.trim().split(/\s+/).map(s => {
      const o = document.createElement('span'); o.textContent = s; return o;
    });
    soz.replaceChildren(...sozcukler.flatMap((o, i) => i ? [' ', o] : [o]));
    const yollar = [...cizim.children];
    if (sakin) { sozcukler.forEach(o => o.classList.add('yandi')); return; }
    yollar.forEach(o => { o.style.strokeDasharray = '1 1'; o.style.strokeDashoffset = '1'; });
    let bekliyor = false;
    const guncelle = () => {
      bekliyor = false;
      const k = serit.getBoundingClientRect();
      if (k.bottom < 0 || k.top > innerHeight) return;
      const pay = Math.min(1, Math.max(0, (innerHeight - k.top) / (innerHeight * .7)));
      yollar.forEach((o, i) => {
        const bas = (i / yollar.length) * .72;
        o.style.strokeDashoffset = String(1 - Math.min(1, Math.max(0, (pay - bas) / .28)));
      });
      sozcukler.forEach((o, i) => o.classList.toggle('yandi', pay > .25 + (i / sozcukler.length) * .4));
    };
    addEventListener('scroll', () => { if (!bekliyor) { bekliyor = true; requestAnimationFrame(guncelle); } }, { passive: true });
    addEventListener('resize', guncelle);
    guncelle();
  });

  /* ---------- Sır parıltısı: ışık karoda fareyi izler ---------- */

  document.querySelectorAll('.karo, .cagri').forEach(karo => {
    karo.addEventListener('pointermove', olay => {
      const k = karo.getBoundingClientRect();
      karo.style.setProperty('--ix', `${olay.clientX - k.left}px`);
      karo.style.setProperty('--iy', `${olay.clientY - k.top}px`);
    }, { passive: true });
  });

  if (sakin || !('IntersectionObserver' in window)) return;
  const kok = document.documentElement;
  kok.classList.add('devinim');

  /* ---------- Cümle dizimi: sözcükler karo gibi oturur, yüklem duvarı uyandırır ---------- */

  const cozumleme = document.querySelector('.cozumleme');
  if (cozumleme) {
    let gecikme = 900;
    const sonraya = (is, ms) => setTimeout(is, ms);
    cozumleme.querySelectorAll('.sozcuk').forEach(sozcuk => {
      const yuklem = sozcuk.classList.contains('yuklem');
      sonraya(() => {
        sozcuk.classList.add('oturdu');
        if (!yuklem || !duvar) return;
        const k = sozcuk.getBoundingClientRect();
        sonraya(() => duvar.dalga(k.left + k.width / 2, k.top + k.height / 2), 180);
      }, gecikme);
      gecikme += yuklem ? 620 : 210;
    });
    const cikti = cozumleme.querySelector('.cozum-cikti b');
    const metin = cikti.textContent;
    cikti.setAttribute('aria-label', metin);
    cikti.textContent = '\u00a0';
    [...metin].forEach((_, i) => sonraya(() => { cikti.textContent = metin.slice(0, i + 1); }, gecikme + i * 38));
  }

  /* ---------- Belirme: içerik hiçbir an gizlenmez ----------
     Öğe ekrana girmeden hemen önce yerine doğru kaymaya başlar. Hızlı kaydırmada
     çoktan görünmüşse oynatılmaz; yavaş kaydıran hareketi, hızlı kaydıran içeriği görür. */

  const gruplar = '.karolar, .komutlar, .kitle, .kartlar, .zaman, .ilkeler, .durum-listesi, .dongu-iz';
  const tekler = '.bolum-basligi, .sol-baslik, .metin-blogu, .defter, .iki-sutun .terminal, .akis-ust, .cagri, .alinti';
  const gozcu = new IntersectionObserver(girdiler => {
    girdiler.forEach(({ isIntersecting, boundingClientRect, target }) => {
      if (!isIntersecting) return;
      gozcu.unobserve(target);
      if (boundingClientRect.top < innerHeight * .92) return;
      target.classList.add('kayar');
      target.addEventListener('animationend', olay => { if (olay.target === target) target.classList.remove('kayar'); });
    });
  }, { rootMargin: '0px 0px 6% 0px' });
  const izle = (oge, sira) => { oge.style.setProperty('--sira', sira); gozcu.observe(oge); };
  document.querySelectorAll(gruplar).forEach(grup => [...grup.children].forEach((o, i) => izle(o, i % 6)));
  document.querySelectorAll(tekler).forEach(o => izle(o, 0));

  /* ---------- Örnek defteri: sekme değişince kod satır satır yazılır ---------- */

  const defter = document.querySelector('[data-defter-kutusu]');
  defter?.querySelectorAll('[data-defter]').forEach(sekme => {
    const oynat = () => {
      const sayfa = defter.querySelector(`[data-defter-sayfa="${sekme.dataset.defter}"]`);
      sayfa.classList.remove('yaziliyor'); void sayfa.offsetWidth; sayfa.classList.add('yaziliyor');
    };
    sekme.addEventListener('click', oynat);
    sekme.addEventListener('focus', () => { if (sekme.matches(':focus-visible')) requestAnimationFrame(oynat); });
  });
})();
