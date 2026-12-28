//! Experimental, independent dense-operation frontend. Read-only f32 CPU
//! views are the sole accepted type. Unsupported metadata never reaches the plan.
type R<T> = Result<T, String>;
struct CpuF32 {
    rows: usize,
    cols: usize,
    row: usize,
    col: usize,
    data: Vec<f32>,
}
impl CpuF32 {
    fn parse(line: &str, role: &str) -> R<Self> {
        let mut it = line.split_ascii_whitespace();
        if it.next() != Some(role) {
            return Err(format!("expected {role}"));
        }
        if it.next() != Some("f32") {
            return Err("expected f32".into());
        }
        if it.next() != Some("cpu") {
            return Err("expected cpu device".into());
        }
        let mut number = || {
            it.next()
                .and_then(|x| x.parse::<usize>().ok())
                .ok_or("expected dimension or stride")
        };
        let (rows, cols, row, col) = (number()?, number()?, number()?, number()?);
        let mut data = Vec::new();
        for token in it {
            let x = token.parse::<f32>().map_err(|_| "invalid f32")?;
            if !x.is_finite() {
                return Err("nonfinite tensor".into());
            }
            data.try_reserve(1).map_err(|_| "input too large")?;
            data.push(x);
        }
        if rows != 0 && cols != 0 {
            let last = (rows - 1)
                .checked_mul(row)
                .and_then(|a| (cols - 1).checked_mul(col)?.checked_add(a))
                .ok_or("stride overflow")?;
            if last >= data.len() {
                return Err("view exceeds storage".into());
            }
        }
        Ok(Self {
            rows,
            cols,
            row,
            col,
            data,
        })
    }
    fn get(&self, i: usize, j: usize) -> f32 {
        self.data[i * self.row + j * self.col]
    }
}
struct Dense {
    x: CpuF32,
    weights: CpuF32,
    bias: CpuF32,
    count: usize,
}
impl Dense {
    fn check(source: &str) -> R<Self> {
        let mut lines = source.lines();
        let mut next = |n, role| {
            CpuF32::parse(lines.next().unwrap_or(""), role).map_err(|e| format!("line {n}: {e}"))
        };
        let x = next(1, "x")?;
        let weights = next(2, "weights")?;
        let bias = next(3, "bias")?;
        if lines.next().is_some() {
            return Err("unexpected fourth line".into());
        }
        if x.cols != weights.rows {
            return Err(format!(
                "line 1 x axis 1 ({}) != line 2 weights axis 0 ({})",
                x.cols, weights.rows
            ));
        }
        if bias.rows != 1 || bias.cols != weights.cols {
            return Err(format!("line 3 bias must be [1,{}]", weights.cols));
        }
        let count = x.rows.checked_mul(weights.cols).ok_or("shape overflow")?;
        if count > 1 << 20 || count.checked_mul(x.cols).is_none_or(|v| v > 1 << 24) {
            return Err("dense work limit exceeded".into());
        }
        Ok(Self {
            x,
            weights,
            bias,
            count,
        })
    }
    fn evaluate(&self) -> R<String> {
        use std::fmt::Write;
        let n = self.weights.cols;
        let mut out = format!("f32 cpu {} {}", self.x.rows, n);
        for idx in 0..self.count {
            let (i, j) = (idx / n, idx % n);
            let mut v = 0.;
            for k in 0..self.x.cols {
                v += self.x.get(i, k) * self.weights.get(k, j);
            }
            v += self.bias.get(0, j);
            if !v.is_finite() {
                return Err("nonfinite dense result".into());
            }
            write!(&mut out, " {}", v.max(0.)).expect("writing to String");
        }
        out.push('\n');
        Ok(out)
    }
}
pub fn lower(source: &str) -> R<String> {
    Dense::check(source)?.evaluate()
}
