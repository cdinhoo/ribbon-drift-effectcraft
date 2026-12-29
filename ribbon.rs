// CD.Loop Flow: two cubic guide rails and a periodic two-phase displacement.
use std::f32::consts::TAU;
type Point = [f32; 2];
type Pixel = [f32; 4];
const META: &str = r#"{
 "api": 1,
 "id": "io.github.cdinhoo.ribbon-drift",
 "name": "CD.Loop Flow",
 "category": "Distort",
 "author": "cdinhoo",
 "version": "1.1.0",
 "description": "Run LoopFlow.jsx to bind two live layer masks by index, or position manual curves.",
 "params": [
  {
   "id": "a0",
   "name": "A Start",
   "type": "point",
   "default": [
    0.08,
    0.27
   ],
   "group": "Manual rails/A"
  },
  {
   "id": "a1",
   "name": "A Handle 1",
   "type": "point",
   "default": [
    0.36,
    0.27
   ],
   "group": "Manual rails/A"
  },
  {
   "id": "a2",
   "name": "A Handle 2",
   "type": "point",
   "default": [
    0.64,
    0.27
   ],
   "group": "Manual rails/A"
  },
  {
   "id": "a3",
   "name": "A End",
   "type": "point",
   "default": [
    0.92,
    0.27
   ],
   "group": "Manual rails/A"
  },
  {
   "id": "b0",
   "name": "B Start",
   "type": "point",
   "default": [
    0.08,
    0.73
   ],
   "group": "Manual rails/B"
  },
  {
   "id": "b1",
   "name": "B Handle 1",
   "type": "point",
   "default": [
    0.36,
    0.73
   ],
   "group": "Manual rails/B"
  },
  {
   "id": "b2",
   "name": "B Handle 2",
   "type": "point",
   "default": [
    0.64,
    0.73
   ],
   "group": "Manual rails/B"
  },
  {
   "id": "b3",
   "name": "B End",
   "type": "point",
   "default": [
    0.92,
    0.73
   ],
   "group": "Manual rails/B"
  },
  {
   "id": "period",
   "name": "Loop (seconds)",
   "type": "slider",
   "default": 3,
   "min": 0.05,
   "max": 600,
   "sliderMax": 12,
   "group": "Animation"
  },
  {
   "id": "travel",
   "name": "Travel (%)",
   "type": "slider",
   "default": 24,
   "min": 0,
   "max": 100,
   "group": "Animation"
  },
  {
   "id": "reverse",
   "name": "Reverse",
   "type": "checkbox",
   "default": false,
   "group": "Animation"
  },
  {
   "id": "phase",
   "name": "Phase (cycles)",
   "type": "slider",
   "default": 0,
   "min": -500,
   "max": 500,
   "sliderMin": 0,
   "sliderMax": 1,
   "group": "Animation"
  },
  {
   "id": "soft",
   "name": "Feather (%)",
   "type": "slider",
   "default": 12,
   "min": 0,
   "max": 50,
   "group": "Animation"
  },
  {
   "id": "blend",
   "name": "Transition",
   "type": "popup",
   "options": [
    "Smooth",
    "Linear",
    "Soft noise",
    "Wipe"
   ],
   "default": 0,
   "group": "Blending"
  },
  {
   "id": "ripple",
   "name": "Turbulence (%)",
   "type": "slider",
   "default": 0,
   "min": 0,
   "max": 50,
   "group": "Blending"
  },
  {
   "id": "ramp",
   "name": "Speed ramp (%)",
   "type": "slider",
   "default": 0,
   "min": -100,
   "max": 100,
   "group": "Blending"
  },
  {
   "id": "manual",
   "name": "Manual phase only",
   "type": "checkbox",
   "default": false,
   "group": "Animation"
  },
  {
   "id": "mix",
   "name": "Mix (%)",
   "type": "slider",
   "default": 100,
   "min": 0,
   "max": 100,
   "group": "Blending"
  },
  {
   "id": "grid",
   "name": "Show mesh",
   "type": "checkbox",
   "default": false,
   "group": "Blending"
  },
  {
   "group": "Masks",
   "id": "maskA",
   "name": "Mask 1",
   "default": 1,
   "type": "slider",
   "min": 1,
   "max": 256,
   "decimals": 0
  },
  {
   "group": "Masks",
   "id": "maskB",
   "name": "Mask 2",
   "default": 2,
   "type": "slider",
   "min": 1,
   "max": 256,
   "decimals": 0
  },
  {
   "group": "Masks",
   "id": "linked",
   "name": "Use linked masks",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Masks",
   "id": "flipA",
   "name": "Invert path 1",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Masks",
   "id": "flipB",
   "name": "Invert path 2",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Mesh",
   "id": "background",
   "name": "Show Background",
   "default": true,
   "type": "checkbox"
  },
  {
   "group": "Mesh",
   "id": "around",
   "name": "Loop Mesh Mode",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Mesh",
   "id": "across",
   "name": "Across Base Points",
   "default": 10,
   "type": "slider",
   "min": 2,
   "max": 30,
   "decimals": 0
  },
  {
   "group": "Mesh",
   "id": "along",
   "name": "Along Base Points",
   "default": 50,
   "type": "slider",
   "min": 2,
   "max": 1000,
   "decimals": 0
  },
  {
   "group": "Animation",
   "id": "side",
   "name": "Move across instead of along",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Flow Map",
   "id": "flow",
   "name": "Draw Flow Map",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Flow Map",
   "id": "amp",
   "name": "Flow Map Amplitude",
   "default": 10,
   "type": "slider",
   "min": -100,
   "max": 100,
   "decimals": 0
  },
  {
   "group": "Flow Map",
   "id": "flowmix",
   "name": "Mix With Background",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Animation",
   "id": "offset",
   "name": "Time Offset (seconds)",
   "default": 0,
   "type": "slider",
   "min": -600,
   "max": 600,
   "decimals": 3
  },
  {
   "group": "Animation",
   "id": "current",
   "name": "Manual Time (seconds)",
   "default": 0,
   "type": "slider",
   "min": -600,
   "max": 600,
   "decimals": 3
  },
  {
   "group": "Masks",
   "id": "densityA",
   "name": "Path 1 density bias",
   "default": 0,
   "type": "slider",
   "min": -90,
   "max": 90,
   "decimals": 0
  },
  {
   "group": "Masks",
   "id": "densityB",
   "name": "Path 2 density bias",
   "default": 0,
   "type": "slider",
   "min": -90,
   "max": 90,
   "decimals": 0
  },
  {
   "group": "Alpha",
   "id": "alpha",
   "name": "Noise blend (%)",
   "default": 0,
   "type": "slider",
   "min": 0,
   "max": 100,
   "decimals": 0
  },
  {
   "group": "Alpha",
   "id": "preview",
   "name": "Preview alpha",
   "default": false,
   "type": "checkbox"
  },
  {
   "group": "Distortion",
   "id": "noiseScale",
   "name": "Noise Scale",
   "default": 100,
   "type": "slider",
   "min": 1,
   "max": 1000,
   "decimals": 0
  },
  {
   "group": "Distortion",
   "id": "seed",
   "name": "Noise Seed",
   "default": 0,
   "type": "slider",
   "min": 0,
   "max": 99999,
   "decimals": 0
  },
  {
   "group": "Animation",
   "id": "slope",
   "name": "Across speed bias",
   "default": 0,
   "type": "slider",
   "min": -100,
   "max": 100,
   "decimals": 0
  },
  {
   "group": "Animation",
   "id": "slope2",
   "name": "Along speed bias",
   "default": 0,
   "type": "slider",
   "min": -100,
   "max": 100,
   "decimals": 0
  },
  {
   "id": "rail0_0",
   "name": "Path 1 sample 1",
   "type": "point",
   "default": [
    0.0,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_1",
   "name": "Path 1 sample 2",
   "type": "point",
   "default": [
    0.0625,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_2",
   "name": "Path 1 sample 3",
   "type": "point",
   "default": [
    0.125,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_3",
   "name": "Path 1 sample 4",
   "type": "point",
   "default": [
    0.1875,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_4",
   "name": "Path 1 sample 5",
   "type": "point",
   "default": [
    0.25,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_5",
   "name": "Path 1 sample 6",
   "type": "point",
   "default": [
    0.3125,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_6",
   "name": "Path 1 sample 7",
   "type": "point",
   "default": [
    0.375,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_7",
   "name": "Path 1 sample 8",
   "type": "point",
   "default": [
    0.4375,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_8",
   "name": "Path 1 sample 9",
   "type": "point",
   "default": [
    0.5,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_9",
   "name": "Path 1 sample 10",
   "type": "point",
   "default": [
    0.5625,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_10",
   "name": "Path 1 sample 11",
   "type": "point",
   "default": [
    0.625,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_11",
   "name": "Path 1 sample 12",
   "type": "point",
   "default": [
    0.6875,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_12",
   "name": "Path 1 sample 13",
   "type": "point",
   "default": [
    0.75,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_13",
   "name": "Path 1 sample 14",
   "type": "point",
   "default": [
    0.8125,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_14",
   "name": "Path 1 sample 15",
   "type": "point",
   "default": [
    0.875,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_15",
   "name": "Path 1 sample 16",
   "type": "point",
   "default": [
    0.9375,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail0_16",
   "name": "Path 1 sample 17",
   "type": "point",
   "default": [
    1.0,
    0.27
   ],
   "group": "Sampled points/Mask 1"
  },
  {
   "id": "rail1_0",
   "name": "Path 2 sample 1",
   "type": "point",
   "default": [
    0.0,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_1",
   "name": "Path 2 sample 2",
   "type": "point",
   "default": [
    0.0625,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_2",
   "name": "Path 2 sample 3",
   "type": "point",
   "default": [
    0.125,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_3",
   "name": "Path 2 sample 4",
   "type": "point",
   "default": [
    0.1875,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_4",
   "name": "Path 2 sample 5",
   "type": "point",
   "default": [
    0.25,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_5",
   "name": "Path 2 sample 6",
   "type": "point",
   "default": [
    0.3125,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_6",
   "name": "Path 2 sample 7",
   "type": "point",
   "default": [
    0.375,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_7",
   "name": "Path 2 sample 8",
   "type": "point",
   "default": [
    0.4375,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_8",
   "name": "Path 2 sample 9",
   "type": "point",
   "default": [
    0.5,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_9",
   "name": "Path 2 sample 10",
   "type": "point",
   "default": [
    0.5625,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_10",
   "name": "Path 2 sample 11",
   "type": "point",
   "default": [
    0.625,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_11",
   "name": "Path 2 sample 12",
   "type": "point",
   "default": [
    0.6875,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_12",
   "name": "Path 2 sample 13",
   "type": "point",
   "default": [
    0.75,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_13",
   "name": "Path 2 sample 14",
   "type": "point",
   "default": [
    0.8125,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_14",
   "name": "Path 2 sample 15",
   "type": "point",
   "default": [
    0.875,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_15",
   "name": "Path 2 sample 16",
   "type": "point",
   "default": [
    0.9375,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  },
  {
   "id": "rail1_16",
   "name": "Path 2 sample 17",
   "type": "point",
   "default": [
    1.0,
    0.73
   ],
   "group": "Sampled points/Mask 2"
  }
 ]
}"#;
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
            (p[41] + p[40]) / p[16].max(0.05)
        } else {
            (time + p[40]) / p[16].max(0.05)
        })
    .rem_euclid(1.) as f32;
    let t = phase - p[23] as f32 * 0.01 * (TAU * phase).sin() / TAU;
    let travel = p[17] as f32 * if p[18] > 0.5 { -0.01 } else { 0.01 };
    let feather = (p[20] as f32 * 0.01).max(1e-6);
    let mode = p[21] as i32;
    let mix = p[25] as f32 * 0.01;
    let grid = p[26] > 0.5;
    if !grid && p[32] > 0.5 && p[37] < 0.5 && p[45] < 0.5 && mix == 0. {
        return;
    }
    let src = dst.to_vec();
    if p[32] < 0.5 {
        dst.fill([0.; 4]);
    }
    let steps = if p[29] > 0.5 {
        (p[35] as usize).clamp(2, 1000)
    } else {
        64
    };
    let periodic = p[33] > 0.5;
    let rail = |j: usize, u: f32| {
        let u = if p[30 + j] > 0.5 { 1. - u } else { u };
        let u = u + u * (1. - u) * p[42 + j] as f32 * 0.01;
        if p[29] < 0.5 {
            return cubic(&p[j * 8..], u);
        }
        let z = u.clamp(0., 1.) * 16.;
        let i = (z as usize).min(15);
        let off = 50 + 34 * j + 2 * i;
        let point = |k: usize| [p[k] as f32, p[k + 1] as f32];
        lerp(point(off), point(off + 2), z - i as f32)
    };
    let rails: Vec<_> = (0..=steps)
        .map(|i| {
            let u = i as f32 / steps as f32;
            [rail(0, u), rail(1, u)]
        })
        .collect();
    let map = |u: f32, v: f32| {
        let z = (if periodic {
            u.rem_euclid(1.)
        } else {
            u.clamp(0., 1.)
        }) * steps as f32;
        let i = (z as usize).min(steps - 1);
        let line = |j: usize| lerp(rails[j][0], rails[j][1], v);
        lerp(line(i), line(i + 1), z - i as f32)
    };
    for i in 0..steps {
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
                    let u = (i as f32 + if flip { 1. - r } else { r }) / steps as f32;
                    let v = if flip { 1. - s } else { s };
                    let index = y * w + x;
                    if grid {
                        if (u * steps as f32).fract() < 0.04 || (v * p[34] as f32).fract() < 0.035 {
                            dst[index] = [0.1, 0.95, 0.78, 1.]
                        }
                        continue;
                    }
                    let edge = if periodic {
                        v.min(1. - v)
                    } else {
                        u.min(1. - u).min(v).min(1. - v)
                    };
                    let amount = smooth(edge / feather) * mix;
                    let noise = if mode == 2 || p[22] > 0. || p[44] > 0. {
                        let u = u * 100. / p[46].max(1.) as f32 + p[47] as f32;
                        let v = v * 100. / p[46].max(1.) as f32;
                        ((u * 23. + v * 7.).sin() + (v * 31. - u * 11.).cos()) * 0.5
                    } else {
                        0.
                    };
                    let t = (t + noise * p[44] as f32 * 0.01 * t * (1. - t)).clamp(0., 1.);
                    let k = match mode {
                        1 => t,
                        2 => smooth(t + noise * t * (1. - t)),
                        3 => smooth((t - u * 0.75) * 4.),
                        _ => smooth(t),
                    };
                    let distance = travel
                        * (1. + (v - 0.5) * p[48] as f32 * 0.02)
                        * (1. + (u - 0.5) * p[49] as f32 * 0.02)
                        * (1. + p[22] as f32 * 0.02 * noise);
                    let origin = map(u, v);
                    let delta_at = |f: f32| {
                        sub(
                            if p[36] > 0.5 {
                                map(u, (v - distance * f).clamp(0., 1.))
                            } else {
                                map(u - distance * f, v)
                            },
                            origin,
                        )
                    };
                    if p[45] > 0.5 {
                        dst[index] = [amount, amount, amount, 1.];
                        continue;
                    }
                    if p[37] > 0.5 {
                        let d = delta_at(1.);
                        let gain = p[38] as f32 * 0.001;
                        let flow = [
                            (0.5 - d[0] * gain).clamp(0., 1.),
                            (0.5 - d[1] * gain).clamp(0., 1.),
                            0.,
                            1.,
                        ];
                        dst[index] = if p[39] > 0.5 {
                            lerp(src[index], flow, amount)
                        } else {
                            flow
                        };
                        continue;
                    }
                    let warp = |f: f32| {
                        let delta = delta_at(f);
                        sample(&src, w, h, [pos[0] + delta[0], pos[1] + delta[1]])
                    };
                    dst[index] = lerp(
                        if p[32] > 0.5 { src[index] } else { [0.; 4] },
                        lerp(warp(t), warp(t - 1.), k),
                        amount,
                    );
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
    if n != 118 || w == 0 || h == 0 || w.saturating_mul(h) > 26_000_000 {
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
    let mut p = vec![
        8., 8., 24., 0., 40., 8., 56., 8., 8., 48., 24., 48., 40., 60., 56., 48., 3., 24., 0., 0.,
        12., 0., 14., 50., 0., 100., 0.,
    ];
    p.resize(118, 0.);
    p[32] = 1.;
    p[35] = 50.;
    p[46] = 100.;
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
