# one-off edit: liquid glass UI and rectangular buttons
css = '''/* liquid glass */
body #u,body #t,body #j,body #pz,body #st,body #mm,body #how,body #m button,body #r button{
background:linear-gradient(135deg,rgba(255,255,255,.24),rgba(255,255,255,.06) 55%,rgba(255,255,255,.14))!important;
-webkit-backdrop-filter:blur(14px) saturate(180%);backdrop-filter:blur(14px) saturate(180%);
border:1px solid rgba(255,255,255,.38)!important;
box-shadow:inset 0 1px 1px rgba(255,255,255,.55),inset 0 -1px 1px rgba(255,255,255,.18),0 8px 28px rgba(0,0,0,.28)!important;
text-shadow:0 1px 3px rgba(0,0,0,.6)}
body #u,body #mm,body #how{border-radius:16px!important}
body #t,body #j,body #pz,body #m button,body #r button{border-radius:12px!important}
body.touch #j{width:96px;height:60px}
body.touch.play #pz{width:56px;height:40px}
body.touch #st{border-radius:22px}
body.touch #st i{border-radius:14px;background:linear-gradient(135deg,rgba(255,255,255,.75),rgba(255,255,255,.35));box-shadow:inset 0 1px 1px #fff,0 4px 14px rgba(0,0,0,.35)}
body #m #play{background:linear-gradient(135deg,rgba(125,221,111,.85),rgba(52,211,153,.6))!important;color:#fff}
body #j:active,body #m button:active{filter:brightness(1.35)}
'''
s = open('page.html', encoding='utf-8').read()
assert '</style>' in s
open('page.html', 'w', encoding='utf-8').write(s.replace('</style>', css + '</style>', 1))
