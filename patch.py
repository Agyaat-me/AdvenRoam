# one-off edit: rounded animated-film style models, big eyes, warmer richer colours
def edit(name, pairs):
    s = open(name, encoding='utf-8').read()
    for a, b in pairs:
        assert a in s, name + ': ' + a
        s = s.replace(a, b, 1)
    open(name, 'w', encoding='utf-8').write(s)
edit('lib.rs', [
('fn meshes()', '''/// A soft rounded clump, darker underneath and lighter on top.
fn puff(a: &mut Vec<f32>, o: V, rx: f32, ry: f32, c: V, n: usize, m: usize) {
    let p = |i: usize, j: usize| {
        let (u, v) = (i as f32 / n as f32 * 6.2832, j as f32 / m as f32 * 3.1416);
        [o[0] + u.cos() * v.sin() * rx, o[1] - v.cos() * ry, o[2] + u.sin() * v.sin() * rx]
    };
    for j in 0..m { for i in 0..n {
        let col = c.map(|x| x * (0.8 + 0.45 * j as f32 / m as f32));
        tri(a, col, [p(i, j), p(i + 1, j), p(i + 1, j + 1)]);
        tri(a, col, [p(i, j), p(i + 1, j + 1), p(i, j + 1)]);
    } }
}
fn meshes()'''),
('pine(&mut m[0]);', 'for k in 0..5 { let f = k as f32; puff(&mut m[0], [0.0, 1.9 + f * 0.95, 0.0], 1.55 - f * 0.27, 0.78, [0.07, 0.34 + f * 0.04, 0.19], 12, 7); }'),
('leaves(&mut m[1], [b[0], b[1] + 0.9, b[2]], b[3], [0.24 + i as f32 * 0.025, 0.43, 0.12], 230, i as i32);',
 'puff(&mut m[1], [b[0], b[1] + 0.9, b[2]], b[3], b[3] * 0.85, [0.3 + i as f32 * 0.035, 0.55, 0.1], 12, 7);'),
('0.78 + 0.4 * h01', '0.93 + 0.12 * h01'),
('    cone(&mut m[4], 0.0, 0.07', '''    puff(&mut m[3], [0.1, 0.5, 0.06], 0.07, 0.05, [1.0, 0.4, 0.6], 5, 3);
    cone(&mut m[4], 0.0, 0.07'''),
('cone(&mut m[5], 1.0 + f * 0.9, 1.55 - f * 0.25, 2.7 + f * 0.95, [0.06 + f * 0.012, 0.22 + f * 0.022, 0.12], 8, 0.0);',
 'puff(&mut m[5], [0.0, 1.9 + f * 0.95, 0.0], 1.55 - f * 0.27, 0.78, [0.07, 0.34 + f * 0.04, 0.19], 7, 4);'),
('blob(&mut m[6], [b[0], b[1] + 0.9, b[2]], b[3], [0.24 + i as f32 * 0.025, 0.43, 0.12]);',
 'puff(&mut m[6], [b[0], b[1] + 0.9, b[2]], b[3], b[3] * 0.85, [0.3 + i as f32 * 0.035, 0.55, 0.1], 7, 4);'),
('leaves(&mut m[i], [b[0], b[1], b[2]], b[3], c, 130, 20 + k as i32);', 'puff(&mut m[i], [b[0], b[1], b[2]], b[3], b[3] * 0.9, c, 11, 7);'),
('leaves(&mut m[i + 1], o, b[3], c, 190, 30 + k as i32);', 'puff(&mut m[i + 1], o, b[3], b[3] * 0.85, c, 11, 7);'),
])
edit('page.html', [
('const eyes=(a,x,y,z)=>{for(const s of[-z,z])oval(a,x,y,s,.05,.05,.05,black)};',
 'const eyes=(a,x,y,z)=>{for(const s of[-z,z]){oval(a,x,y,s,.12,.13,.11,[.97,.97,.95]);oval(a,x+.048,y,s*1.08,.055,.075,.07,black);oval(a,x+.078,y+.022,s*1.1,.018,.022,.022,[1,1,1])}};'),
('c*=.8+.4*N(v.xz*9.+v.y*7.);', 'c*=.94+.12*N(v.xz*9.+v.y*7.);'),
('c=pow(c,vec3(1./2.2));', 'c=pow(c,vec3(1./2.2));float lu=dot(c,vec3(.3,.59,.11));c=clamp(mix(vec3(lu),c,1.3)*vec3(1.05,1.01,.96)+.012,0.,1.);'),
])
