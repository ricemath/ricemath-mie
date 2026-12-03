use ricemath_mie::{Complex, amplitude as am, asymmetry as asy, backscatter as bs};
use ricemath_mie::{coefficients as co, efficiency as ef};

macro_rules! block {
    ($t:ty, $bits:ident, $tag:literal) => {{
        let sets: [($t, Complex<$t>, $t, [$t; 2], [$t; 2]); 2] = [
            (2.0, Complex::new(1.5, 0.25), 0.5, [1.0, 2.5], [1.0, 3.0]),
            (5.5, Complex::new(1.25, 0.0625), -0.25, [0.5, 4.0], [2.0, 1.0]),
        ];
        let mut w = vec![Complex::real(0.0 as $t); 400];
        let mut a = vec![Complex::real(0.0 as $t); 400];
        let mut b = vec![Complex::real(0.0 as $t); 400];
        println!("  // {}", $tag);
        let mut rows: Vec<(&str, Vec<Vec<String>>)> = Vec::new();
        macro_rules! row {
            ($name:literal, |$x:ident, $m:ident, $mu:ident, $xs:ident, $ws:ident| $e:expr) => {{
                let mut v = Vec::new();
                for ($x, $m, $mu, $xs, $ws) in sets {
                    let _ = (&$mu, &$xs, &$ws);
                    v.push($e);
                }
                rows.push(($name, v));
            }};
        }
        row!("terms", |x, m, mu, xs, ws| vec![co::terms(x).unwrap().to_string()]);
        row!("work_len", |x, m, mu, xs, ws| vec![co::work_len(x).unwrap().to_string()]);
        row!("coefficients", |x, m, mu, xs, ws| {
            let n = co::coefficients(x, m, &mut a[..co::terms(x).unwrap()], &mut b[..co::terms(x).unwrap()]).unwrap();
            vec![n.to_string(), $bits(a[0].re), $bits(a[0].im), $bits(b[n - 1].re), $bits(b[n - 1].im)]
        });
        row!("internal_coefficients", |x, m, mu, xs, ws| {
            let k = co::terms(x).unwrap();
            let n = co::internal_coefficients(x, m, &mut a[..k], &mut b[..k]).unwrap();
            vec![n.to_string(), $bits(a[0].re), $bits(a[0].im), $bits(b[n - 1].re), $bits(b[n - 1].im)]
        });
        row!("forward_amplitude", |x, m, mu, xs, ws| {
            let c = am::forward_amplitude(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap();
            vec![$bits(c.re), $bits(c.im)]
        });
        row!("back_amplitude", |x, m, mu, xs, ws| {
            let c = am::back_amplitude(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap();
            vec![$bits(c.re), $bits(c.im)]
        });
        row!("amplitude_s1", |x, m, mu, xs, ws| {
            let c = am::amplitude_s1(x, m, mu, &mut w[..co::work_len(x).unwrap()]).unwrap();
            vec![$bits(c.re), $bits(c.im)]
        });
        row!("amplitude_s2", |x, m, mu, xs, ws| {
            let c = am::amplitude_s2(x, m, mu, &mut w[..co::work_len(x).unwrap()]).unwrap();
            vec![$bits(c.re), $bits(c.im)]
        });
        row!("q_ext_optical_theorem", |x, m, mu, xs, ws| vec![$bits(am::q_ext_optical_theorem(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("asymmetry", |x, m, mu, xs, ws| vec![$bits(asy::asymmetry(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("q_pr", |x, m, mu, xs, ws| vec![$bits(asy::q_pr(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("q_back", |x, m, mu, xs, ws| vec![$bits(bs::q_back(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("lidar_ratio", |x, m, mu, xs, ws| vec![$bits(bs::lidar_ratio(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("q_ext", |x, m, mu, xs, ws| vec![$bits(ef::q_ext(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("q_sca", |x, m, mu, xs, ws| vec![$bits(ef::q_sca(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("q_abs", |x, m, mu, xs, ws| vec![$bits(ef::q_abs(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("single_scattering_albedo", |x, m, mu, xs, ws| vec![$bits(ef::single_scattering_albedo(x, m, &mut w[..co::work_len(x).unwrap()]).unwrap())]);
        row!("mean_q_ext", |x, m, mu, xs, ws| vec![$bits(ef::mean_q_ext(&xs, &ws, m, &mut w[..co::work_len(xs[1].max(xs[0])).unwrap()]).unwrap())]);
        row!("mean_q_sca", |x, m, mu, xs, ws| vec![$bits(ef::mean_q_sca(&xs, &ws, m, &mut w[..co::work_len(xs[1].max(xs[0])).unwrap()]).unwrap())]);
        row!("mean_q_abs", |x, m, mu, xs, ws| vec![$bits(ef::mean_q_abs(&xs, &ws, m, &mut w[..co::work_len(xs[1].max(xs[0])).unwrap()]).unwrap())]);
        row!("anomalous_diffraction_q_ext", |x, m, mu, xs, ws| vec![$bits(ef::anomalous_diffraction_q_ext(x, m).unwrap())]);
        row!("anomalous_diffraction_q_abs", |x, m, mu, xs, ws| vec![$bits(ef::anomalous_diffraction_q_abs(x, m).unwrap())]);
        for (name, v) in rows {
            let items: Vec<String> = v.iter().map(|r| format!("[qw({})]", r.join(" "))).collect();
            println!("    {}_{} => [{}],", name, $tag, items.join(", "));
        }
    }};
}

fn b64(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn b32(v: f32) -> String {
    format!("{:08x}", v.to_bits())
}

fn main() {
    block!(f64, b64, "f64");
    block!(f32, b32, "f32");
}
