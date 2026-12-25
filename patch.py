# one-off edit: the hiker now looks like the boy on the logo
s = open('page.html', encoding='utf-8').read()
i, j = s.index('const skin='), s.index('let face=null')
new = '''const skin=[.93,.66,.48],jacket=[.85,.1,.07],trim=[.6,.06,.05],pants=[.17,.18,.23],boot=[.34,.18,.08],sole=[.12,.08,.05],pack=[.07,.27,.46],flap=[.05,.19,.34],hair=[.15,.08,.05];
const part=f=>{const a=[];f(a);return solid(a)};
const torso=part(a=>{oval(a,0,1.19,0,.4,.66,.52,jacket);oval(a,0,.91,0,.34,.28,.42,pants);oval(a,0,.99,0,.39,.12,.49,trim);
oval(a,-.1,1.47,0,.34,.24,.44,jacket);oval(a,0,1.55,0,.15,.14,.15,skin);
oval(a,-.27,1.19,0,.32,.62,.46,pack);oval(a,-.3,1.44,0,.33,.22,.47,flap);oval(a,-.42,1.07,0,.14,.28,.33,flap);
for(const z of[-.25,.25])oval(a,-.25,1.08,z,.17,.3,.12,pack);for(const z of[-.15,.15]){box(a,.19,1.27,z,.04,.42,.07,flap);box(a,0,1.5,z,.36,.04,.07,flap)}
oval(a,.02,1.8,0,.44,.46,.42,skin);for(const z of[-.21,.21])oval(a,0,1.77,z,.09,.13,.06,skin);
eyes(a,.19,1.8,.09);for(const z of[-.09,.09])box(a,.23,1.9,z,.03,.025,.1,hair);oval(a,.235,1.73,0,.07,.07,.07,skin);box(a,.205,1.65,0,.02,.02,.1,trim);
oval(a,-.05,1.93,0,.48,.34,.48,hair);oval(a,-.13,1.8,0,.34,.36,.45,hair);
for(const[x,y,z,w,h,d]of[[.14,1.99,-.08,.2,.14,.16],[.15,2.01,.09,.19,.15,.15],[0,2.1,0,.18,.2,.16],[-.12,2.07,-.12,.17,.2,.15],[-.11,2.08,.13,.18,.18,.15],[.08,2.08,-.14,.14,.17,.13],[-.23,1.96,0,.2,.16,.22],[.06,2.07,.15,.13,.16,.13]])oval(a,x,y,z,w,h,d,hair)});
const legs=[-.11,.11].map(z=>part(a=>{oval(a,0,.67,z,.21,.5,.2,pants);oval(a,0,.33,z,.17,.44,.17,pants);oval(a,.05,.13,z,.33,.23,.2,boot);box(a,.05,.025,z,.3,.05,.19,sole)}));
const arms=[-.31,.31].map(z=>part(a=>{oval(a,0,1.27,z,.17,.36,.16,jacket);oval(a,0,1.03,z,.14,.34,.13,jacket);oval(a,0,.89,z,.14,.08,.14,trim);oval(a,0,.81,z,.12,.14,.11,skin)}));
'''
open('page.html', 'w', encoding='utf-8').write(s[:i] + new + s[j:])
