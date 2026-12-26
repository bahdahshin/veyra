#[derive(Clone, Copy)]
enum Op {
    Input,
    Add(usize, usize),
    Mul(usize, usize),
    Relu(usize),
}
#[derive(Default)]
struct Tape(Vec<(f64, Op)>);
impl Tape {
    fn push(&mut self, op: Op) -> usize {
        let x = |i: usize| self.0[i].0;
        let value = match op {
            Op::Input => panic!("use input"),
            Op::Add(a, b) => x(a) + x(b),
            Op::Mul(a, b) => x(a) * x(b),
            Op::Relu(a) => x(a).max(0.),
        };
        assert!(value.is_finite());
        self.0.push((value, op));
        self.0.len() - 1
    }
    fn input(&mut self, v: f64) -> usize {
        assert!(v.is_finite());
        self.0.push((v, Op::Input));
        self.0.len() - 1
    }
    fn backward(&self, out: usize) -> Vec<f64> {
        let mut g = vec![0.; self.0.len()];
        g[out] = 1.;
        for i in (0..=out).rev() {
            let d = g[i];
            match self.0[i].1 {
                Op::Input => {}
                Op::Add(a, b) => {
                    g[a] += d;
                    g[b] += d
                }
                Op::Mul(a, b) => {
                    g[a] += d * self.0[b].0;
                    g[b] += d * self.0[a].0
                }
                Op::Relu(a) => {
                    if self.0[a].0 > 0. {
                        g[a] += d
                    }
                }
            }
        }
        assert!(g.iter().all(|v| v.is_finite()));
        g
    }
}
fn objective(w: f64, b: f64) -> (f64, [f64; 2]) {
    let mut t = Tape::default();
    let weight = t.input(w);
    let bias = t.input(b);
    let mut total = t.input(0.);
    for v in [1., 2.] {
        let x = t.input(v);
        let m = t.push(Op::Mul(x, weight));
        let z = t.push(Op::Add(m, bias));
        let a = t.push(Op::Relu(z));
        let sq = t.push(Op::Mul(a, a));
        total = t.push(Op::Add(total, sq))
    }
    let g = t.backward(total);
    (t.0[total].0, [g[weight], g[bias]])
}
#[test]
fn gradient() {
    assert_eq!(objective(0., 0.), (0., [0., 0.]));
    assert_eq!(objective(2., 1.), (34., [26., 16.]));
    for (w, b) in [(2., 1.), (2., -3.), (-2., -1.)] {
        let h = 1e-5;
        let d = objective(w, b).1;
        for (j, (a, c)) in [(h, 0.), (0., h)].into_iter().enumerate() {
            let diff = (objective(w + a, b + c).0 - objective(w - a, b - c).0) / (2. * h);
            assert!((d[j] - diff).abs() < 1e-7);
        }
    }
}
