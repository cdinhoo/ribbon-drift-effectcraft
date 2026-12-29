// CD.Loop Flow: two cubic guide rails and a periodic two-phase displacement.
use std::f32::consts::TAU;
type Point = [f32; 2];
type Pixel = [f32; 4];
const META: &str = r#"{
 "api":1,"id":"io.github.cdinhoo.ribbon-drift","name":"CD.Loop Flow",
 "category":"Distort","author":"cdinhoo","version":"1.0.0",
 "description":"Animate a still between two cubic rails. Place both rails in the same direction.",
 "params":[
 {"id":"a0","name":"A Start","type":"point","default":[0.08,0.27]},
 {"id":"a1","name":"A Handle 1","type":"point","default":[0.36,0.27]},
 {"id":"a2","name":"A Handle 2","type":"point","default":[0.64,0.27]},
 {"id":"a3","name":"A End","type":"point","default":[0.92,0.27]},
 {"id":"b0","name":"B Start","type":"point","default":[0.08,0.73]},
 {"id":"b1","name":"B Handle 1","type":"point","default":[0.36,0.73]},
 {"id":"b2","name":"B Handle 2","type":"point","default":[0.64,0.73]},
 {"id":"b3","name":"B End","type":"point","default":[0.92,0.73]},
 {"id":"period","name":"Loop (seconds)","type":"slider","default":3,"min":0.05,"max":600,"sliderMax":12},
 {"id":"travel","name":"Travel (%)","type":"slider","default":24,"min":0,"max":100},
 {"id":"reverse","name":"Reverse","type":"checkbox","default":false},
 {"id":"phase","name":"Phase (cycles)","type":"slider","default":0,"min":-500,"max":500,"sliderMin":0,"sliderMax":1},
 {"id":"soft","name":"Feather (%)","type":"slider","default":12,"min":0,"max":50},
 {"id":"blend","name":"Transition","type":"popup","options":["Smooth","Linear","Soft noise","Wipe"],"default":0},
 {"id":"ripple","name":"Turbulence (%)","type":"slider","default":0,"min":0,"max":50},
 {"id":"ramp","name":"Speed ramp (%)","type":"slider","default":0,"min":-100,"max":100},
 {"id":"manual","name":"Manual phase only","type":"checkbox","default":false},
 {"id":"mix","name":"Mix (%)","type":"slider","default":100,"min":0,"max":100},
 {"id":"grid","name":"Show mesh","type":"checkbox","default":false}
 ]}"#;
#[no_mangle]
pub extern "C" fn ec_api_version() -> i32 {
    2
}
#[no_mangle]
pub extern "C" fn ec_manifest_ptr() -> *const u8 {
    META.as_ptr()
}
#[no_mangle]
pub extern "C" fn ec_manifest_len() -> usize {
    META.len()
}
thread_local! {static SPACE:std::cell::RefCell<Vec<u64>>=Default::default();}
#[no_mangle]
pub extern "C" fn ec_alloc(bytes: usize) -> *mut u64 {
    SPACE.with(|c| {
        let mut a = c.borrow_mut();
        a.resize(bytes.div_ceil(8), 0);
        a.as_mut_ptr()
    })
}
fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - b[0] * a[1]
}
fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn cubic(p: &[f64], t: f32) -> Point {
    let s = 1. - t;
    std::array::from_fn(|i| {
        s * s * s * p[i] as f32
            + 3. * s * t * (s * p[i + 2] as f32 + t * p[i + 4] as f32)
            + t * t * t * p[i + 6] as f32
    })
}
fn sample(src: &[Pixel], w: usize, h: usize, p: Point) -> Pixel {
    let x = (p[0] - 0.5).clamp(0., (w - 1) as f32);
    let y = (p[1] - 0.5).clamp(0., (h - 1) as f32);
    let (i, j) = (x as usize, y as usize);
    let row = |k: usize| {
        lerp(
            src[k * w + i],
            src[k * w + (i + 1).min(w - 1)],
            x - i as f32,
        )
    };
    lerp(row(j), row((j + 1).min(h - 1)), y - j as f32)
}
fn render(dst: &mut [Pixel], w: usize, h: usize, p: &[f64], time: f64) {
    let phase = (p[19]
        + if p[24] > 0.5 {
            0.
        } else {
            time / p[16].max(0.05)
        })
    .rem_euclid(1.) as f32;
    let t = phase - p[23] as f32 * 0.01 * (TAU * phase).sin() / TAU;
    let travel = p[17] as f32 * if p[18] > 0.5 { -0.01 } else { 0.01 };
    let feather = (p[20] as f32 * 0.01).max(1e-6);
    let mode = p[21] as i32;
    let mix = p[25] as f32 * 0.01;
    let grid = p[26] > 0.5;
    if !grid && (mix == 0. || travel == 0.) {
        return;
    }
    let src = dst.to_vec();
    const STEPS: usize = 64;
    let rails: Vec<_> = (0..=STEPS)
        .map(|i| {
            let u = i as f32 / STEPS as f32;
            [cubic(p, u), cubic(&p[8..], u)]
        })
        .collect();
    let map = |u: f32, v: f32| {
        let z = u.clamp(0., 1.) * STEPS as f32;
        let i = (z as usize).min(STEPS - 1);
        let line = |j: usize| lerp(rails[j][0], rails[j][1], v);
        lerp(line(i), line(i + 1), z - i as f32)
    };
    for i in 0..STEPS {
        let [a, b] = rails[i];
        let [c, d] = rails[i + 1];
        for (base, x1, y1, flip) in [(a, c, b, false), (d, b, c, true)] {
            let ex = sub(x1, base);
            let ey = sub(y1, base);
            let det = cross(ex, ey);
            if det.abs() < 1e-5 {
                continue;
            }
            let lo = |k: usize| base[k].min(x1[k]).min(y1[k]).floor() as usize;
            let hi = |k: usize| base[k].max(x1[k]).max(y1[k]).ceil() as usize;
            for y in lo(1)..hi(1).min(h) {
                for x in lo(0)..hi(0).min(w) {
                    let pos = [x as f32 + 0.5, y as f32 + 0.5];
                    let q = sub(pos, base);
                    let (r, s) = (cross(q, ey) / det, cross(ex, q) / det);
                    if r < -1e-6 || s < -1e-6 || r + s > 1.000001 {
                        continue;
                    }
                    let u = (i as f32 + if flip { 1. - r } else { r }) / STEPS as f32;
                    let v = if flip { 1. - s } else { s };
                    let index = y * w + x;
                    if grid {
                        if (u * 16.).fract() < 0.04 || (v * 8.).fract() < 0.035 {
                            dst[index] = [0.1, 0.95, 0.78, 1.]
                        }
                        continue;
                    }
                    let edge = u.min(1. - u).min(v).min(1. - v);
                    let amount = smooth(edge / feather) * mix;
                    let noise = if mode == 2 || p[22] > 0. {
                        ((u * 23. + v * 7.).sin() + (v * 31. - u * 11.).cos()) * 0.5
                    } else {
                        0.
                    };
                    let k = match mode {
                        1 => t,
                        2 => smooth(t + noise * t * (1. - t)),
                        3 => smooth((t - u * 0.75) * 4.),
                        _ => smooth(t),
                    };
                    let distance = travel * (1. + p[22] as f32 * 0.02 * noise);
                    let origin = map(u, v);
                    let warp = |f: f32| {
                        let delta = sub(map(u - distance * f, v), origin);
                        sample(&src, w, h, [pos[0] + delta[0], pos[1] + delta[1]])
                    };
                    dst[index] = lerp(src[index], lerp(warp(t), warp(t - 1.), k), amount);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ec_render2(
    px: *mut Pixel,
    w: usize,
    h: usize,
    params: *const f64,
    n: usize,
    time: f64,
    _scale: f64,
    _prev: usize,
    _pt: f64,
    _next: usize,
    _nt: f64,
    _flags: i32,
) -> i32 {
    if n != 27 || w == 0 || h == 0 || w.saturating_mul(h) > 26_000_000 {
        return 1;
    }
    render(
        std::slice::from_raw_parts_mut(px, w * h),
        w,
        h,
        std::slice::from_raw_parts(params, n),
        time,
    );
    0
}
#[test]
fn period_and_bounds() {
    let mut p = [
        8., 8., 24., 0., 40., 8., 56., 8., 8., 48., 24., 48., 40., 60., 56., 48., 3., 24., 0., 0.,
        12., 0., 14., 50., 0., 100., 0.,
    ];
    let src: Vec<_> = (0..4096)
        .map(|i| [(i % 64) as f32 / 64., (i / 64) as f32 / 64., 0., 1.])
        .collect();
    for mode in 0..4 {
        p[21] = mode as f64;
        let frame = |t| {
            let mut a = src.clone();
            render(&mut a, 64, 64, &p, t);
            a
        };
        assert_eq!(frame(0.), frame(3.));
        let f = frame(0.63);
        assert_eq!(f, frame(3.63));
        assert_eq!(f[0], src[0]);
        assert_ne!(f, src);
        assert!(f.iter().all(|v| v[3] == 1.));
    }
}
