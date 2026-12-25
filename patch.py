# one-off edit: a light green tint on "Roam" in the title
s = open('page.html', encoding='utf-8').read()
assert '<h1>AdvenRoam</h1>' in s and '</style>' in s
css = '''body #m #mb h1 em{font-style:normal;background:linear-gradient(180deg,#f4fff4 30%,#bfe8bd 62%,#6faa72);
-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;color:transparent}
'''
s = s.replace('<h1>AdvenRoam</h1>', '<h1>Adven<em>Roam</em></h1>', 1)
open('page.html', 'w', encoding='utf-8').write(s.replace('</style>', css + '</style>', 1))
