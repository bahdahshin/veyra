mod module {
    use std::process::Command;

    pub struct Checked(String);
    impl Checked {
        pub fn open(path: &str, certificate: &str) -> Result<Self, String> {
            let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            if source != include_str!("partition.vy") {
                return Err("module contract changed".into());
            }
            let replay = Command::new("target/debug/veyra")
                .args(["replay", path, certificate])
                .output().map_err(|e| e.to_string())?;
            if !replay.status.success() {
                return Err("module replay failed".into());
            }
            Ok(Self(source))
        }

        pub fn compose(&self, caller: &str) -> String {
            format!("{}\n{caller}", self.0)
        }
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let module = module::Checked::open(&args[2], &args[1])?;
    let caller = std::fs::read_to_string(&args[3]).map_err(|e| e.to_string())?;
    print!("{}", module.compose(&caller));
    Ok(())
}
