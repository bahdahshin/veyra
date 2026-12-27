fn main() {
    for arg in ["true", "false"] {
        let src = format!("fn main()->u32{{if {arg} {{3}} else {{8}}}}");
        let p = veyra::Program::load(&src).unwrap();
        print!("{}", String::from_utf8(p.reference_output().unwrap()).unwrap());
        if std::env::args().len() > 1 {
            break;
        }
    }
}
