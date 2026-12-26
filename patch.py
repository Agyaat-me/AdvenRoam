# one-off edit: airplane mode (button or F key)
def edit(name, pairs):
    s = open(name, encoding='utf-8').read()
    for a, b in pairs:
        assert a in s, name + ': ' + a
        s = s.replace(a, b, 1)
    open(name, 'w', encoding='utf-8').write(s)
edit('lib.rs', [
('out: [f32; 32], third: bool,', 'out: [f32; 32], third: bool, fly: bool,'),
('out: [0.0; 32], third: false }', 'out: [0.0; 32], third: false, fly: false }'),
('        self.p = [x, y, z];\n        self.walked += (x - ox).hypot(z - oz);', '''        if self.fly {
            // nose follows the view; W and S set the speed, A and D turn
            self.yaw += s * dt * 1.4;
            let v = (16.0 + 9.0 * f) * dt;
            let (a, b) = self.yaw.sin_cos();
            x = self.p[0] + a * self.pit.cos() * v;
            z = self.p[2] - b * self.pit.cos() * v;
            y = (self.p[1] + self.pit.sin() * v).max(height(x, z).max(8.0) + 2.0).min(90.0);
            self.vy = 0.0;
        }
        self.p = [x, y, z];
        if !self.fly { self.walked += (x - ox).hypot(z - oz); }'''),
('if best < 3.0 {', 'if best < 3.0 && !self.fly {'),
('let bob = if moving {', 'let bob = if moving && !self.fly {'),
('        let (sp, cp) = self.pit.sin_cos();\n        let mut e', '        self.out[31] = self.pit;\n        let (sp, cp) = self.pit.sin_cos();\n        let mut e'),
('if self.third {', 'if self.third || self.fly {'),
('while d < 4.0 {', 'while d < if self.fly { 9.0 } else { 4.0 } {'),
('if self.trees.iter().any(', 'if !self.fly && self.trees.iter().any('),
('static mut G: Option<Game> = None;', '''static mut G: Option<Game> = None;
#[no_mangle]
pub extern "C" fn set_fly(on: i32) {
    let g = game();
    g.fly = on != 0;
    g.vy = 0.0;
    if g.fly { g.p[1] += 10.0; g.pit = 0.12; }
}'''),
])
edit('page.html', [
('<button id=j>', '<button id=fb>\u2708 Fly</button><button id=j>'),
('</style>', '''#fb{position:fixed;right:20px;bottom:calc(112px + env(safe-area-inset-bottom,0px));width:96px;height:48px;border-radius:12px;border:1px solid #fff6;color:#fff;font:700 15px system-ui;text-shadow:0 1px 3px #0009;touch-action:none;background:linear-gradient(135deg,#ffffff3d,#ffffff0f);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px)}
</style>'''),
('function setView(){', '''let fly=0;
const plane=model(a=>{const red=[.85,.1,.07],white=[.93,.93,.9],blue=[.07,.27,.46],dark=[.1,.1,.12];
oval(a,0,0,0,3.4,.8,.8,red);oval(a,.45,.34,0,.9,.42,.55,blue);oval(a,1.68,0,0,.35,.4,.4,white);box(a,1.88,0,0,.05,1.5,.14,dark);
box(a,.25,.08,0,.9,.1,5.2,white);box(a,.25,.09,2.5,.9,.12,.3,red);box(a,.25,.09,-2.5,.9,.12,.3,red);
box(a,-1.5,.08,0,.55,.08,1.8,white);box(a,-1.55,.5,0,.55,.8,.08,white);
for(const z of[-.55,.55]){box(a,.5,-.45,z,.08,.5,.08,dark);oval(a,.5,-.72,z,.4,.4,.14,dark)}});
function toggleFly(){fly^=1;W_.set_fly(fly);$('fb').textContent=fly?'Land':'\u2708 Fly'}
$('fb').onpointerdown=toggleFly;addEventListener('keydown',e=>{if(playing&&e.code=='KeyF'&&!e.repeat)toggleFly()});
function setView(){'''),
('if(third)hiker(', 'if(fly)items.push({m:plane,k:4,r:o[30]-1.5708,a:o[31],piv:0,x:o[27],y:o[28],z:o[29],s:1});else if(third)hiker('),
])
