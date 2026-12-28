#![allow(static_mut_refs)]
const N: usize = 129;
fn hash(x: i32, z: i32) -> f32 {
    let n = x.wrapping_mul(374761393).wrapping_add(z.wrapping_mul(668265263));
    let n = (n ^ ((n as u32 >> 13) as i32)).wrapping_mul(1274126177);
    ((n as u32 >> 16) & 1023) as f32 / 1023.0
}
fn noise(x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor() as i32, z.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - x.floor()), s(z - z.floor()));
    let row = |j| hash(i, j) + (hash(i + 1, j) - hash(i, j)) * u;
    row(j) + (row(j + 1) - row(j)) * v
}
fn height(x: f32, z: f32) -> f32 {
    // low hills in the south rise gradually into high ones to the north
    let p = (-z / 540.0).clamp(0.0, 1.0);
    let hill = (noise(x / 45.0, z / 45.0) - 0.45) * (4.0 + 16.0 * p) + noise(x / 16.0, z / 16.0) * (1.5 + 3.0 * p) + noise(x / 5.0, z / 5.0) * 0.7;
    let mut h = 10.5 + 26.0 * p * p.sqrt() + hill;
    // one winding river of uneven width, and a few irregular pools
    let bend = (noise(x / 37.0, 3.1) - 0.5) * 34.0 + (noise(x / 11.0, 9.7) - 0.5) * 8.0;
    let wide = 11.0 + noise(x / 23.0, 5.5) * 8.0;
    let mut wet = (1.0 - (z + 80.0 - bend).abs() / wide) * 1.3;
    if z < -25.0 && z > -200.0 { wet = wet.max((noise(x / 24.0 + 40.0, z / 24.0 + 7.0) - 0.72) * 6.0); }
    let t = wet.clamp(0.0, 1.0);
    h += (7.1 - h) * t * t * (3.0 - 2.0 * t);
    h
}
fn rnd(x: f32, z: f32, k: i32) -> f32 { hash((x as i32).wrapping_add(k * 7919), (z as i32).wrapping_sub(k * 104729)) }

type V = [f32; 3];
fn tri(a: &mut Vec<f32>, c: V, p: [V; 3]) { for q in p { a.extend_from_slice(&q); a.extend_from_slice(&c); } }
fn cone(a: &mut Vec<f32>, y: f32, r: f32, t: f32, c: V, n: usize, r2: f32) {
    for i in 0..n {
        let p = |j: usize, r: f32, y: f32| { let q = j as f32 / n as f32 * 6.2832; [q.cos() * r, y, q.sin() * r] };
        let s = c.map(|v| v * (0.9 + (i % 3) as f32 * 0.08));
        tri(a, s, [p(i, r, y), p(i + 1, r, y), p(i + 1, r2, t)]);
        if r2 > 0.0 { tri(a, s, [p(i, r, y), p(i + 1, r2, t), p(i, r2, t)]); }
    }
}
fn blob(a: &mut Vec<f32>, o: V, r: f32, c: V) {
    let ring = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
    let add = |p: V| [p[0] + o[0], p[1] + o[1], p[2] + o[2]];
    for i in 0..4 { for s in [1.0, -1.0] {
        tri(a, c.map(|v| v * (0.9 + i as f32 * 0.06)), [add(ring[i]), add(ring[(i + 1) % 4]), add([0.0, r * s * 0.85, 0.0])]);
    } }
}
fn h01(i: i32, k: i32) -> f32 { hash(i * 37 + 11, k * 91 + 5) }
/// A ragged spray of small leaves around `o`.
fn leaves(a: &mut Vec<f32>, o: V, r: f32, c: V, n: i32, seed: i32) {
    for i in 0..n {
        let q = |k: i32| h01(seed * 1000 + i, k) * 2.0 - 1.0;
        let (mut x, mut y, mut z) = (q(1), q(2), q(3));
        let l = (x * x + y * y + z * z).sqrt().max(0.001);
        let d = r * (0.55 + 0.45 * h01(i, seed + 7)) / l;
        x = o[0] + x * d; y = o[1] + y * d * 0.8; z = o[2] + z * d;
        let s = r * 0.14;
        let col = c.map(|v| v * (0.75 + 0.5 * h01(i, seed + 13)));
        tri(a, col, [[x + q(4) * s, y + s * 0.6, z + q(5) * s], [x - s, y - s * 0.3, z + q(6) * s], [x + s * 0.7, y - s * 0.5, z - s * 0.8]]);
    }
}
/// Tiers of drooping, needle-covered boughs.
fn pine(a: &mut Vec<f32>) {
    for k in 0..11 {
        let f = k as f32;
        let (y, r) = (1.5 + f * 0.42, 1.65 * (1.0 - f / 12.0));
        let n = 11 - k / 3;
        for i in 0..n {
            let q = (i as f32 + h01(i, k) * 0.7) / n as f32 * 6.2832 + f * 0.9;
            let (s, c) = q.sin_cos();
            let len = r * (0.8 + 0.35 * h01(k, i));
            let col = [0.05 + f * 0.006, 0.19 + f * 0.015 + h01(i, k + 3) * 0.05, 0.1];
            let at = |d: f32, side: f32, y: f32| [c * d - s * side, y, s * d + c * side];
            let (root, tip) = (at(0.05, 0.0, y + 0.55), at(len, 0.0, y - 0.18));
            let (l, rt) = (at(len * 0.6, len * 0.24, y - 0.06), at(len * 0.6, -len * 0.24, y - 0.06));
            tri(a, col, [root, l, tip]);
            tri(a, col.map(|v| v * 0.82), [root, tip, rt]);
        }
    }
    cone(a, 5.6, 0.22, 6.6, [0.11, 0.33, 0.12], 7, 0.0);
}
fn rock(a: &mut Vec<f32>) {
    let point = |i: usize, j: usize| {
        let (u, v) = ((i % 14) as f32 / 14.0 * 6.2832, j as f32 / 8.0 * 3.1416);
        let bump = if j == 0 || j == 8 { 1.0 } else { 0.93 + 0.12 * h01((i % 14) as i32, j as i32) };
        [u.cos() * v.sin() * 0.85 * bump, 0.2 - v.cos() * 0.6 * bump, u.sin() * v.sin() * 0.75 * bump]
    };
    for j in 0..8 { for i in 0..14 {
        let col = [0.45, 0.43, 0.4].map(|v: f32| v * (0.85 + 0.3 * h01(i as i32, j as i32 + 40)));
        tri(a, col, [point(i, j), point(i + 1, j), point(i + 1, j + 1)]);
        tri(a, col, [point(i, j), point(i + 1, j + 1), point(i, j + 1)]);
    } }
}
/// A soft rounded clump, darker underneath and lighter on top.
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
fn meshes() -> [Vec<f32>; 13] {
    let mut m: [Vec<f32>; 13] = Default::default();
    let bark = [0.3, 0.2, 0.12];
    let crown = [[0.0, 3.0, 0.0, 1.4], [0.9, 2.5, 0.3, 0.9], [-0.8, 2.7, -0.4, 1.0], [0.1, 3.9, 0.1, 0.9], [0.2, 2.6, -0.9, 0.8]];
    cone(&mut m[0], 0.0, 0.26, 5.6, bark, 10, 0.05);
    for k in 0..5 { let f = k as f32; puff(&mut m[0], [0.0, 1.9 + f * 0.95, 0.0], 1.55 - f * 0.27, 0.78, [0.07, 0.34 + f * 0.04, 0.19], 12, 7); }
    cone(&mut m[1], 0.0, 0.3, 3.5, bark, 10, 0.14);
    for (i, b) in crown.iter().enumerate() {
        puff(&mut m[1], [b[0], b[1] + 0.9, b[2]], b[3], b[3] * 0.85, [0.3 + i as f32 * 0.035, 0.55, 0.1], 12, 7);
    }
    rock(&mut m[2]);
    for i in 0..12 {
        let f = i as f32 * 2.4;
        let (s, c) = f.sin_cos();
        let (x, z, h) = (c * (0.05 + 0.02 * i as f32), s * (0.05 + 0.02 * i as f32), 0.3 + 0.3 * h01(i, 2));
        let col = [0.32 + 0.14 * h01(i, 3), 0.52, 0.18];
        let (a, b, mid) = ([x - s * 0.025, 0.0, z + c * 0.025], [x + s * 0.025, 0.0, z - c * 0.025], [x * 1.5, h * 0.7, z * 1.5]);
        tri(&mut m[3], col.map(|v| v * 0.8), [a, b, mid]);
        tri(&mut m[3], col, [a, mid, [x * 2.6, h, z * 2.6]]);
    }
    puff(&mut m[3], [0.1, 0.5, 0.06], 0.07, 0.05, [1.0, 0.4, 0.6], 5, 3);
    cone(&mut m[4], 0.0, 0.07, 3.0, [0.4, 0.3, 0.2], 8, 0.05);
    tri(&mut m[4], [0.9, 0.16, 0.1], [[0.0, 3.0, 0.0], [1.2, 2.65, 0.0], [0.0, 2.3, 0.0]]);
    // cheap versions of the two trees for the distance
    cone(&mut m[5], 0.0, 0.26, 3.4, bark, 5, 0.1);
    for k in 0..5 { let f = k as f32; puff(&mut m[5], [0.0, 1.9 + f * 0.95, 0.0], 1.55 - f * 0.27, 0.78, [0.07, 0.34 + f * 0.04, 0.19], 7, 4); }
    cone(&mut m[6], 0.0, 0.28, 3.1, bark, 5, 0.15);
    for (i, b) in crown.iter().enumerate() {
        puff(&mut m[6], [b[0], b[1] + 0.9, b[2]], b[3], b[3] * 0.85, [0.3 + i as f32 * 0.035, 0.55, 0.1], 7, 4);
    }
    // birch (7), autumn maple (8), tall spruce (9); 10..=12 are their distant versions
    let white = [0.82, 0.8, 0.74];
    for (hi, lo) in [(true, false), (false, true)] {
        let i = if lo { 10 } else { 7 };
        cone(&mut m[i], 0.0, 0.17, 4.6, white, if hi { 8 } else { 4 }, 0.07);
        if hi { for k in 0..5 { cone(&mut m[i], 0.6 + k as f32 * 0.62, 0.165 - k as f32 * 0.012, 0.68 + k as f32 * 0.62, [0.16, 0.14, 0.12], 8, 0.155 - k as f32 * 0.012); } }
        cone(&mut m[i + 1], 0.0, 0.34, 3.0, bark, if hi { 10 } else { 4 }, 0.16);
        for (k, b) in [[0.0, 3.9, 0.0, 0.9], [0.4, 4.7, 0.2, 0.7], [-0.4, 4.4, -0.3, 0.7]].iter().enumerate() {
            let c = [0.46, 0.6 + k as f32 * 0.03, 0.16];
            if hi { puff(&mut m[i], [b[0], b[1], b[2]], b[3], b[3] * 0.9, c, 11, 7); } else { blob(&mut m[i], [b[0], b[1], b[2]], b[3], c); }
        }
        for (k, b) in crown.iter().enumerate() {
            let c = [0.74, 0.3 + k as f32 * 0.06, 0.07];
            let o = [b[0] * 1.15, b[1] + 0.8, b[2] * 1.15];
            if hi { puff(&mut m[i + 1], o, b[3], b[3] * 0.85, c, 11, 7); } else { blob(&mut m[i + 1], o, b[3], c); }
        }
        cone(&mut m[i + 2], 0.0, 0.24, 6.0, bark, if hi { 8 } else { 4 }, 0.05);
        let tiers = if hi { 9 } else { 4 };
        for k in 0..tiers {
            let f = k as f32 / tiers as f32;
            cone(&mut m[i + 2], 1.2 + f * 5.4, 1.15 * (1.0 - f * 0.75), 1.2 + f * 5.4 + if hi { 1.3 } else { 2.2 }, [0.04, 0.17 + f * 0.1, 0.13], if hi { 14 } else { 7 }, 0.0);
        }
    }
    m
}

const TOWER: f32 = 42.0;
/// How far inside the river's channel a point is (0 on dry land); pools do not count.
fn river(x: f32, z: f32) -> f32 {
    let bend = (noise(x / 37.0, 3.1) - 0.5) * 34.0 + (noise(x / 11.0, 9.7) - 0.5) * 8.0;
    let wide = 11.0 + noise(x / 23.0, 5.5) * 8.0;
    (1.0 - (z + 80.0 - bend).abs() / wide).max(0.0)
}
struct Game {
    stones: Vec<(f32, f32)>, safe: (f32, f32), climb: f32, lookout: bool,
    p: V, vy: f32, yaw: f32, pit: f32, t: f32, center: Option<(f32, f32)>,
    start: (f32, f32), route: Vec<(f32, f32)>, next: usize, stamina: f32, walked: f32, trees: Vec<V>,
    mesh: [Vec<f32>; 13], inst: [Vec<f32>; 13], land: Vec<f32>, out: [f32; 36], third: bool, fly: bool,
}
impl Game {
    fn new() -> Game {
        let mut x = 0.0;
        while height(x, 0.0) < 9.5 || height(x, 0.0) > 24.0 { x += 3.0; }
        let mut route = vec![(x, 0.0)];
        for i in 0..12 {
            // each checkpoint is further north, taking the gentlest of five ways
            let p = route[route.len() - 1];
            let z = -55.0 - 47.0 * i as f32;
            let (mut best, mut low) = (p.0, 1e9);
            for dx in [-26.0, -13.0, 0.0, 13.0, 26.0] {
                let climb = (height(p.0 + dx, z) - height(p.0, p.1) - 4.0).abs() + rnd(dx, z, 3) * 3.0;
                if climb < low { best = p.0 + dx; low = climb; }
            }
            route.push((best, z));
        }
        let start = route.remove(0);
        let mut g = Game { p: [x, height(x, 0.0), 0.0], vy: 0.0, yaw: 0.0, pit: 0.0, t: 0.0, center: None, start, route, next: 0, stamina: 1.0, walked: 0.0,
            trees: vec![], mesh: meshes(), inst: Default::default(), land: vec![0.0; N * N * 3], out: [0.0; 36], third: false, stones: vec![], safe: (x, 0.0), climb: 0.0, lookout: false, fly: false };
        g.stones = g.crossing();
        g
    }
    /// Stepping stones where the trail first meets the deep water of the river.
    fn crossing(&self) -> Vec<(f32, f32)> {
        let pts: Vec<(f32, f32)> = std::iter::once(self.start).chain(self.route.iter().copied()).collect();
        for w in pts.windows(2) {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = dx.hypot(dz);
            let at = |d: f32| (w[0].0 + dx * d / len, w[0].1 + dz * d / len);
            let wet = |d: f32| { let p = at(d); river(p.0, p.1) > 0.0 && height(p.0, p.1) < 8.25 };
            let mut d = 0.0;
            while d < len && !wet(d) { d += 0.25; }
            if d < len {
                let mut out = vec![];
                let mut s = d + 0.4;
                while s < len && (wet(s) || wet(s - 1.4)) { out.push(at(s)); s += 2.8; }
                return out;
            }
        }
        vec![]
    }
    fn build(&mut self, cx: f32, cz: f32) {
        for (i, v) in self.land.chunks_mut(3).enumerate() {
            let sp = if self.lookout { 10.0 } else { 1.5 };
            let (x, z) = (cx - 64.0 * sp + (i % N) as f32 * sp, cz - 64.0 * sp + (i / N) as f32 * sp);
            v.copy_from_slice(&[x, height(x, z), z]);
        }
        for (i, v) in self.inst.iter_mut().enumerate() { if i != 4 { v.clear(); } }
        self.trees.clear();
        let route = &self.route;
        let near = |a: f32, b: f32| route.iter().any(|r| (r.0 - a).hypot(r.1 - b) < 7.0);
        let pts: Vec<(f32, f32)> = std::iter::once(self.start).chain(self.route.iter().copied()).collect();
        let path = |a: f32, b: f32, width: f32| pts.windows(2).any(|w| {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let t = (((a - w[0].0) * dx + (b - w[0].1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            (a - w[0].0 - dx * t).hypot(b - w[0].1 - dz * t) < width
        });
        for &(a, b) in &self.stones { self.inst[2].extend_from_slice(&[a, 7.55, b, 1.0]); }
        if self.lookout {
            for i in 0..100 { for j in 0..100 {
                let (gi, gj) = ((cx / 10.0).round() + i as f32 - 50.0, (cz / 10.0).round() + j as f32 - 50.0);
                let (a, b) = (gi * 10.0 + rnd(gi, gj, 2) * 9.0, gj * 10.0 + rnd(gi, gj, 3) * 9.0);
                let y = height(a, b);
                if y < 9.0 || y > 48.0 || rnd(gi, gj, 1) > 0.6 || path(a, b, 3.2) { continue; }
                let kind = rnd(gi, gj, 20);
                let k = if y < 19.0 && kind < 0.35 { 6 } else if kind > 0.7 { 12 } else { 5 };
                self.inst[k].extend_from_slice(&[a, y - 0.2, b, 1.2 + rnd(gi, gj, 4)]);
            } }
            return;
        }
        // a few loose pebbles, unevenly scattered along the dirt trail
        for (n, w) in pts.windows(2).enumerate() {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = dx.hypot(dz);
            for i in 0..(len / 0.9) as i32 {
                let k = n as i32 * 101;
                if h01(i, k + 1) > 0.3 { continue; }
                let t = (i as f32 + h01(i, k + 2)) * 0.9 / len;
                let side = (h01(i, k + 3) - 0.5) * 3.2;
                let (a, b) = (w[0].0 + dx * t - dz / len * side, w[0].1 + dz * t + dx / len * side);
                let y = height(a, b);
                if y > 8.5 && (a - cx).abs() < 84.0 && (b - cz).abs() < 84.0 { self.inst[2].extend_from_slice(&[a, y - 0.03, b, 0.05 + 0.13 * h01(i, k + 4)]); }
            }
        }
        // rockfalls across the trail, each with one gap, and a few lone boulders
        for (n, w) in pts.windows(2).enumerate() {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = dx.hypot(dz);
            let k = n as i32 * 131;
            let mut spots = vec![];
            if n % 2 == 1 {
                let gap = (h01(n as i32, k) - 0.5) * 4.0;
                for i in 0..9 {
                    let side = (i as f32 - 4.0) * 1.4;
                    if (side - gap).abs() > 1.8 { spots.push((0.45 + 0.04 * h01(i, k + 1), side, 0.6 + 0.5 * h01(i, k + 2))); }
                }
            }
            for i in 1..(len / 19.0) as i32 + 1 {
                if h01(i, k + 3) < 0.6 { spots.push(((i as f32 * 19.0 - 9.0 * h01(i, k + 4)) / len, (h01(i, k + 5) - 0.5) * 3.6, 0.6 + 0.8 * h01(i, k + 6))); }
            }
            for (t, side, size) in spots {
                let (a, b) = (w[0].0 + dx * t - dz / len * side, w[0].1 + dz * t + dx / len * side);
                let y = height(a, b);
                if y > 8.5 && !near(a, b) && (a - cx).abs() < 84.0 && (b - cz).abs() < 84.0 {
                    self.inst[2].extend_from_slice(&[a, y - 0.1, b, size]);
                    self.trees.push([a, b, 0.7 * size]);
                }
            }
        }
        let t = route[route.len() - 1];
        for (a, b) in [(-2.2, -2.2), (2.2, -2.2), (-2.2, 2.2), (2.2, 2.2)] { self.trees.push([t.0 + a, t.1 + b, 0.45]); }
        for i in 0..60 { for j in 0..60 {
            let (gi, gj) = (((cx - 84.0) / 2.8).ceil() + i as f32, ((cz - 84.0) / 2.8).ceil() + j as f32);
            let (x, z) = (gi * 2.8, gj * 2.8);
            let q = rnd(gi, gj, 1);
            let (a, b) = (x + rnd(gi, gj, 2) * 2.6, z + rnd(gi, gj, 3) * 2.6);
            let (y, s) = (height(a, b), 0.7 + rnd(gi, gj, 4) * 0.8);
            // stones in the river beds
            if y < 8.6 && q > 0.75 { self.inst[2].extend_from_slice(&[a, y, b, s]); }
            if y < 9.0 || y > 48.0 { continue; }
            if near(a, b) || path(a, b, 3.2) {
            } else if q < 0.68 && y < 32.0 {
                let kind = rnd(gi, gj, 20);
                let k = if y < 19.0 && q < 0.24 { [1, 7, 8][(kind * 2.99) as usize] } else if kind > 0.7 { 9 } else { 0 };
                // both detail levels overlap in a band, so the page can fade between them
                let d = (a - cx).hypot(b - cz);
                if d < 46.0 { self.inst[k].extend_from_slice(&[a, y - 0.2, b, s]); }
                if d >= 19.0 { self.inst[k + if k < 2 { 5 } else { 3 }].extend_from_slice(&[a, y - 0.2, b, s]); }
                self.trees.push([a, b, 0.22 * s]);
            } else if q > 0.93 {
                self.inst[2].extend_from_slice(&[a, y - 0.1, b, s * 1.3]);
                self.trees.push([a, b, 0.85 * s]);
            }
            if (x - cx).abs() < 36.0 && (z - cz).abs() < 36.0 {
                for k in 0..4 {
                    let (a, b) = (x + rnd(gi, gj, 5 + k) * 4.0, z + rnd(gi, gj, 9 + k) * 4.0);
                    let y = height(a, b);
                    if y > 9.0 && y < 32.0 && !path(a, b, 1.8) { self.inst[3].extend_from_slice(&[a, y - 0.05, b, 0.6 + rnd(gi, gj, 13 + k) * 0.7]); }
                }
            }
        } }
    }
    fn update(&mut self, dt: f32, f: f32, s: f32, run: bool, jump: bool, lx: f32, ly: f32, aspect: f32) {
        self.t += dt;
        self.yaw += lx;
        self.pit = (self.pit + ly).clamp(-1.0, 1.0);
        let moving = f != 0.0 || s != 0.0;
        // no running starts on the river bed or the stepping stones
        let ford = river(self.p[0], self.p[2]) > 0.0 && height(self.p[0], self.p[2]) < 8.25;
        let run = run && moving && !ford && self.stamina > 0.15;
        let tired = if self.stamina < 0.15 { 0.55 } else { 1.0 };
        // wading is slow, and slower the deeper it gets (the water surface is at 8)
        let depth = (8.0 - self.p[1]).clamp(0.0, 1.0);
        let wade = if depth > 0.05 { 0.6 - 0.2 * depth } else { 1.0 };
        let step = if run { 7.5 } else { 4.0 } * wade * tired * dt / (f * f + s * s).sqrt().max(1.0);
        let (sy, cy) = self.yaw.sin_cos();
        let mut x = self.p[0] + (sy * f + cy * s) * step;
        let (wx, wz) = (sy * f + cy * s, -cy * f + sy * s);
        let mut z = self.p[2] + (-cy * f + sy * s) * step;
        let (ox, oz) = (self.p[0], self.p[2]);
        let len = (x - ox).hypot(z - oz);
        let grade = if len > 1e-4 { (height(x, z) - height(ox, oz)) / len } else { 0.0 };
        let k = if grade > 1.5 { 0.0 } else { 1.0 / (1.0 + grade.max(0.0) * 1.3) };
        x = ox + (x - ox) * k;
        z = oz + (z - oz) * k;
        let cost = if moving { grade.max(0.0) * 0.07 + if run { 0.09 } else { 0.004 } } else { -0.12 };
        self.stamina = (self.stamina - cost * dt).clamp(0.0, 1.0);
        for t in &self.trees {
            let d = (x - t[0]).hypot(z - t[1]);
            if d < t[2] && d > 0.0 { x = t[0] + (x - t[0]) / d * t[2]; z = t[1] + (z - t[1]) / d * t[2]; }
        }
        // the lookout tower stands on the last checkpoint, with a ladder on its south side
        let (tx, tz) = self.route[self.route.len() - 1];
        let base = height(tx, tz);
        let top = base + TOWER;
        let lad = (x - tx).abs() < 0.8 && self.p[1] < base + 3.0 && z > tz + 2.0 && z < tz + 3.3;
        let deck = !self.fly && self.p[1] > top - 0.6 && (ox - tx).abs() < 2.3 && (oz - tz).abs() < 2.3;
        if self.climb == 0.0 {
            if !self.fly && lad && wz < -0.3 { self.climb = 1.0; }
            if deck && (x - tx).abs() < 0.8 && z > tz + 1.8 && wz > 0.3 { self.climb = -1.0; self.p[1] = top - 0.1; }
        }
        let mut ground = height(x, z).max(7.0);
        if self.stones.iter().any(|q| (x - q.0).hypot(z - q.1) < 0.8) { ground = ground.max(8.35); }
        if deck && self.climb == 0.0 { ground = top; x = x.clamp(tx - 1.9, tx + 1.9); z = z.clamp(tz - 1.9, tz + 1.9); }
        if jump && self.p[1] <= ground + 0.1 { self.vy = 7.0; }
        self.vy -= 18.0 * dt;
        let mut y = self.p[1] + self.vy * dt;
        if y < ground { y = ground; self.vy = 0.0; }
        if self.fly {
            // nose follows the view; W and S set the speed, A and D turn
            self.climb = 0.0;
            self.yaw += s * dt * 1.4;
            let v = (16.0 + 9.0 * f) * dt;
            let (a, b) = self.yaw.sin_cos();
            x = self.p[0] + a * self.pit.cos() * v;
            z = self.p[2] - b * self.pit.cos() * v;
            y = (self.p[1] + self.pit.sin() * v).max(height(x, z).max(8.0) + 2.0).min(90.0);
            self.vy = 0.0;
        }
        if self.climb != 0.0 {
            y = self.p[1] + self.climb * f * 7.0 * dt;
            x = tx; z = tz + 2.55; self.vy = 0.0;
            if y >= top { y = top; z = tz + 1.4; self.climb = 0.0; }
            else if y <= base { y = base; z = tz + 3.6; self.climb = 0.0; }
        }
        // the river's deep current carries you back to the bank you came from
        let mut swept = 0.0;
        if river(x, z) > 0.0 && y < 7.75 { x = self.safe.0; z = self.safe.1; y = height(x, z); self.vy = 0.0; swept = 1.0; }
        else if height(x, z) > 8.45 && self.climb == 0.0 && y < height(x, z) + 0.1 { self.safe = (x, z); }
        self.out[35] = swept;
        self.out[34] = base;
        self.out[33] = if self.climb == 0.0 && y > ground + 0.25 { 1.0 } else { 0.0 };
        self.p = [x, y, z];
        if !self.fly { self.walked += (x - ox).hypot(z - oz); }
        let high = !self.fly && y > base + 9.0 && (x - tx).hypot(z - tz) < 8.0;
        let grid = if high { 48.0 } else { 12.0 };
        let c = ((x / grid).round() * grid, (z / grid).round() * grid);
        let rebuilt = self.center != Some(c) || high != self.lookout;
        self.lookout = high;
        self.out[32] = if high { 10.0 } else { 1.5 };
        if rebuilt { self.center = Some(c); self.build(c.0, c.1); }
        self.inst[4].clear();
        let (mut best, mut bearing) = (0.0, 0.0);
        if let Some(&q) = self.route.get(self.next) {
            best = (q.0 - x).hypot(q.1 - z);
            bearing = (q.0 - x).atan2(z - q.1) - self.yaw;
            let last = self.next + 1 == self.route.len();
            if best < 3.0 && !self.fly && (!last || y > top - 1.0) { self.next += 1; self.stamina = 1.0; }
            self.inst[4].extend_from_slice(&[q.0, height(q.0, q.1) + if last { TOWER } else { 0.0 }, q.1, 1.6]);
        }
        let found = self.next;
        let bob = if moving && !self.fly { (self.walked * 3.2).sin() * 0.06 } else { 0.0 };
        self.out[24..27].copy_from_slice(&[self.stamina, y - 7.0, self.walked]);
        self.out[27..31].copy_from_slice(&[x, y, z, self.yaw]);
        self.out[31] = self.pit;
        let (sp, cp) = self.pit.sin_cos();
        let mut e = [x, y + 1.7 + bob, z];
        if self.third || self.fly {
            // pull back from the head, stopping short of any tree trunk
            let head = [x, y + 1.9, z];
            let mut d = 0.0;
            while d < if self.fly { 9.0 } else { 4.0 } {
                let n = d + 0.25;
                let (a, b) = (head[0] - sy * cp * n, head[2] + cy * cp * n);
                if !self.fly && self.trees.iter().any(|t| (a - t[0]).hypot(b - t[1]) < t[2] + 0.35) { break; }
                d = n;
            }
            e = [head[0] - sy * cp * d, head[1] - sp * d, head[2] + cy * cp * d];
            e[1] = e[1].max(height(e[0], e[2]).max(8.0) + 0.4);
        }
        let r = [cy, 0.0, sy];
        let fw = [sy * cp, sp, -cy * cp];
        let up = [-sy * sp, cp, cy * sp];
        let dot = |v: V| v[0] * e[0] + v[1] * e[1] + v[2] * e[2];
        let fy = 1.5 * (aspect * 1.5).min(1.0);
        let fx = fy / aspect;
        let o = &mut self.out;
        o[..8].copy_from_slice(&[e[0], e[1], e[2], self.t, found as f32, best, bearing, if rebuilt { 1.0 } else { 0.0 }]);
        for i in 0..3 { o[8 + i * 4..12 + i * 4].copy_from_slice(&[r[i] * fx, up[i] * fy, fw[i] * 1.0002, fw[i]]); }
        o[20..24].copy_from_slice(&[-dot(r) * fx, -dot(up) * fy, -dot(fw) * 1.0002 - 0.4, -dot(fw)]);
    }
}
static mut G: Option<Game> = None;
#[no_mangle]
pub extern "C" fn set_fly(on: i32) {
    let g = game();
    g.fly = on != 0;
    g.vy = 0.0;
    if g.fly { g.p[1] += 10.0; g.pit = 0.12; }
}
fn game() -> &'static mut Game { unsafe { G.get_or_insert_with(Game::new) } }
#[no_mangle]
pub extern "C" fn update(dt: f32, f: f32, s: f32, run: i32, jump: i32, lx: f32, ly: f32, aspect: f32) { game().update(dt, f, s, run != 0, jump != 0, lx, ly, aspect) }
static mut TRAIL: [f32; 26] = [0.0; 26];
/// Start and the twelve checkpoints as x, z pairs.
#[no_mangle]
pub extern "C" fn trail() -> *const f32 {
    let g = game();
    unsafe {
        for (i, p) in std::iter::once(g.start).chain(g.route.iter().copied()).enumerate() { TRAIL[i * 2] = p.0; TRAIL[i * 2 + 1] = p.1; }
        TRAIL.as_ptr()
    }
}
#[no_mangle]
pub extern "C" fn set_view(third: i32) { game().third = third != 0 }
#[no_mangle]
pub extern "C" fn ptr(k: usize) -> *const f32 { let g = game(); match k { 0 => g.out.as_ptr(), 1 => g.land.as_ptr(), 2..=14 => g.mesh[k - 2].as_ptr(), _ => g.inst[k - 15].as_ptr() } }
#[no_mangle]
pub extern "C" fn len(k: usize) -> usize { let g = game(); match k { 0 => g.out.len(), 1 => g.land.len(), 2..=14 => g.mesh[k - 2].len(), _ => g.inst[k - 15].len() } }
