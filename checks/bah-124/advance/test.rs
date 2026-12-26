use std::{collections::HashMap, fs, path::Path, process::Command};
#[derive(Clone, Hash, PartialEq, Eq)]
struct Key {
    units: Vec<String>,
    assumptions: String,
    checker: String,
}
#[derive(Default)]
struct Cache(HashMap<Key, Vec<u8>>);
impl Cache {
    fn check(&mut self, k: Key, dir: &Path) -> Result<bool, String> {
        let src = dir.join("input.vy");
        fs::write(&src, k.units.join("\n")).unwrap();
        let tmp = dir.join("candidate");
        let hit = self.0.contains_key(&k);
        let candidate = if let Some(bytes) = self.0.get(&k) {
            bytes.clone()
        } else {
            let result = Command::new("target/debug/veyra")
                .arg("certify")
                .arg(&src)
                .arg("-o")
                .arg(&tmp)
                .output()
                .unwrap();
            if !result.status.success() {
                return Err(String::from_utf8_lossy(&result.stderr).into());
            }
            let bytes = fs::read(&tmp).unwrap();
            fs::remove_file(tmp).unwrap();
            bytes
        };
        let cert = dir.join("evidence");
        fs::write(&cert, &candidate).unwrap();
        let r = Command::new("target/debug/veyra")
            .arg("replay")
            .arg(src)
            .arg(cert)
            .output()
            .unwrap();
        if !r.status.success() {
            self.0.remove(&k);
            return Err(String::from_utf8_lossy(&r.stderr).into());
        }
        self.0.insert(k, candidate);
        Ok(hit)
    }
}
#[test]
fn invalidation() {
    let path = std::env::var("CASE_DIR").unwrap();
    let dir = Path::new(&path);
    let key = Key {
        units: vec![
            "fn f(x:u8)->u8{x}".into(),
            "fn g(x:u8)->u8{f(x)}".into(),
            "proof p(x:u8){g(x)==x}".into(),
        ],
        assumptions: "finite".into(),
        checker: veyra::VERSION.into(),
    };
    let mut cache = Cache::default();
    for i in 0..6 {
        let mut k = key.clone();
        match i {
            0..=2 => k.units[i].push(' '),
            3 => k.assumptions.push('!'),
            4 => k.checker.push('!'),
            _ => {}
        }
        assert_eq!(cache.check(k.clone(), dir), Ok(false));
        assert_eq!(cache.check(k.clone(), dir), Ok(true));
        let mut fresh = Cache::default();
        fresh.check(k.clone(), dir).unwrap();
        assert_eq!(cache.0[&k], fresh.0[&k]);
    }
    cache.0.get_mut(&key).unwrap().pop();
    assert!(cache
        .check(key.clone(), dir)
        .unwrap_err()
        .contains("missing case"));
    assert!(!cache.0.contains_key(&key));
    let mut bad = key;
    bad.units[0] = "fn f(x:u8)->u8{if x==255u8{0u8}else{x}}".into();
    assert!(cache.check(bad, dir).unwrap_err().contains("x=255"))
}
