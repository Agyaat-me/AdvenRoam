# one-off edit: equal menu buttons, one text style, textured title
css = '''/* menu: equal buttons, uniform text */
body #m #mb button,body #m #mb #play{display:flex;align-items:center;justify-content:center;box-sizing:border-box;width:100%;height:48px;padding:0 12px!important;margin:5px 0!important;
font:600 15px/1.2 system-ui,-apple-system,Segoe UI,Roboto,sans-serif!important;letter-spacing:.02em;text-shadow:0 1px 3px rgba(0,0,0,.6)}
body #m p,body #m #how{font:500 14px/1.5 system-ui,-apple-system,Segoe UI,Roboto,sans-serif;letter-spacing:.02em}
body #m #how{white-space:pre-line}
/* title: rock grain over a snow-to-sandstone fade */
body #m #mb h1{font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;font-weight:900;letter-spacing:.01em;line-height:1.2;
background:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.09' numOctaves='4'/%3E%3CfeColorMatrix values='0 0 0 0 .25 0 0 0 0 .16 0 0 0 0 .09 0 0 0 2.4 -.9'/%3E%3C/filter%3E%3Crect width='160' height='160' filter='url(%23n)'/%3E%3C/svg%3E"),linear-gradient(180deg,#fff 30%,#f3d9a8 62%,#b98552)!important;
-webkit-background-clip:text!important;background-clip:text!important;color:transparent!important;-webkit-text-fill-color:transparent!important;text-shadow:none!important;filter:drop-shadow(0 3px 2px rgba(0,0,0,.55))}
'''
s = open('page.html', encoding='utf-8').read()
assert '</style>' in s
open('page.html', 'w', encoding='utf-8').write(s.replace('</style>', css + '</style>', 1))
