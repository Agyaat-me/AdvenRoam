# one-off edit: same glass on all menu buttons, no green on Play or the game name
css = '''/* menu: plain glass */
body #m #mb button,body #m #mb #play{
background:linear-gradient(135deg,rgba(255,255,255,.24),rgba(255,255,255,.06) 55%,rgba(255,255,255,.14))!important;
border:1px solid rgba(255,255,255,.38)!important;border-radius:12px!important;color:#fff!important;
box-shadow:inset 0 1px 1px rgba(255,255,255,.55),inset 0 -1px 1px rgba(255,255,255,.18),0 8px 28px rgba(0,0,0,.28)!important}
body #m #mb h1{background:none!important;color:#fff!important;-webkit-text-fill-color:#fff;text-shadow:0 3px 12px rgba(0,0,0,.5)}
body #m button{-webkit-tap-highlight-color:transparent}
body #m{background:rgba(8,16,20,.38)!important}
'''
s = open('page.html', encoding='utf-8').read()
assert '</style>' in s
open('page.html', 'w', encoding='utf-8').write(s.replace('</style>', css + '</style>', 1))
