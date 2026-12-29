// Export only printable ASCII without quotes. Each string represents
// one LF-terminated line. Do not splice arbitrary PTX into Coq commands.
#[allow(dead_code)]
mod driver {
    include!("../bah-109/driver.rs");
    pub fn accepted(source: &str) -> bool {
        admits(source)
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let source = std::fs::read_to_string(args.next().unwrap()).unwrap();
    assert!(driver::accepted(&source), "unsupported source");
    let ptx = std::fs::read_to_string(args.next().unwrap()).unwrap();
    assert!(args.next().is_none());
    let lines = ptx.strip_suffix('\n').unwrap().split('\n').map(|line| {
        assert!(line.bytes().all(|b| (32..=126).contains(&b) && b != b'"'));
        format!("\"{line}\"")
    });
    println!("From Coq Require Import List NArith Permutation String. Require Import Replay Core Gpu Ptx Typing GpuUnit.");
    println!("Import ListNotations. Open Scope string_scope.");
    println!(
        "Definition deployed := [{}].",
        lines.collect::<Vec<_>>().join(";\n")
    );
    println!("Theorem exact_module : deployed = moduleText. Proof. vm_compute; reflexivity. Qed.");
    // Recover the operator independently from the parser because the
    // typing judgment groups all arithmetic under a single constructor.
    let defs = veyra::parse(&source).unwrap();
    let veyra::Kind::Binary(op, _, _) = &defs[0].body.kind else {
        panic!("expected a binary operator")
    };
    let operation = match op.as_str() {
        "+" => "Add",
        "-" => "Sub",
        "*" => "Mul",
        "/" => "Div",
        "%" => "Rem",
        _ => panic!("unsupported arithmetic"),
    };
    println!("Definition operation := Core.{operation}.");
    println!(
        "Theorem accepted_unit : program empty [] unit0 /\\
        exists rest, unit0 = Decl 0 false [(1,U32);(2,U32)] U32
          (Node Arithmetic [Node (Name 1) []; Node (Name 2) []])
          (Ann Arithmetic [Ann (Name 1) [] U32; Ann (Name 2) [] U32] U32) :: rest.
        Proof. split; [exact checked0|eexists; reflexivity]. Qed.
        Print Assumptions exact_module. Print Assumptions accepted_unit."
    );
    println!(
        r#"Close Scope string_scope.
        Theorem compiled_add ts m i fuel :
          Permutation ts (seq 0 192) -> i < 131 ->
          deployed = moduleText /\ program empty [] unit0 /\
          descend 1 (sourceBinary operation (m (4*i)) (m (4*(131+i)))) [] (3+fuel) =
          Some (Scalar (launch (device vector 1048) N.mul N.add (fun x=>x) ts m (1048+4*i)),fuel).
        Proof.
          intros P B. split; [exact exact_module|]. split; [exact checked0|].
          exact (add_lowering ts m i fuel P B).
        Qed. Print Assumptions compiled_add."#
    );
}
