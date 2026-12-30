From Coq Require Import List String DecimalString Arith NArith Lia Permutation.
Require Import Replay Core Gpu.
Import ListNotations.

(* Only the two straight-line kernels. Base address %a0 denotes relative
   offset zero. Guard branches return directly. No implicit fusion. *)
Inductive ins :=
| Block (d:nat) | Thread (d:nat)
| Mad (d x k y:nat) | Guard (x k:nat)
| Quot (d x k:nat) | Modulo (d x k:nat)
| Scale (d x k:nat) | Base (d x:nat)
| Read (fp:bool) (d a off:nat)
| Sum (d x y:nat) | Product (d x y:nat) | Acc (d x y:nat)
| MaxZero (d x:nat) | Store (fp:bool) (a off x:nat).

Definition vector := [
  Block 0; Thread 1; Mad 2 0 64 1; Guard 2 131;
  Scale 1 2 4; Base 2 1; Read false 3 2 0; Read false 4 2 524;
  Sum 5 3 4; Store false 2 1048 5].
Definition linear := [
  Thread 0; Guard 0 15; Quot 1 0 5; Modulo 2 0 5;
  Scale 1 1 8; Scale 2 2 4; Scale 3 0 4;
  Base 4 1; Base 5 2; Base 6 3;
  Read true 0 4 0; Read true 1 4 4; Read true 2 5 24;
  Read true 3 5 44; Read true 4 5 64;
  Product 5 0 2; Product 6 1 3; Acc 7 5 6; Acc 7 7 4;
  MaxZero 8 7; Store true 6 84 8].

Section Printer.
Local Open Scope string_scope.
Definition dec n := NilZero.string_of_uint (Nat.to_uint n).
Definition r n := "%r" ++ dec n.
Definition a n := "%a" ++ dec n.
Definition f n := "%f" ++ dec n.
Definition reg fp := if (fp:bool) then f else r.
Definition fmt fp := if (fp:bool) then "f32 " else "u32 ".
Definition addr x off :=
  "[" ++ a x ++ (if Nat.eqb off 0 then "" else "+" ++ dec off) ++ "]".
Definition line s := "    " ++ s ++ ";".
Definition render label op :=
  match op with
  | Guard x k => [line ("setp.ge.u32 %p, " ++ r x ++ ", " ++ dec k);
                  line ("@%p bra " ++ label)]
  | _ => [line (
    match op with
    | Block d => "mov.u32 " ++ r d ++ ", %ctaid.x"
    | Thread d => "mov.u32 " ++ r d ++ ", %tid.x"
    | Mad d x k y => "mad.lo.u32 " ++ r d ++ ", " ++ r x ++ ", " ++ dec k ++ ", " ++ r y
    | Quot d x k => "div.u32 " ++ r d ++ ", " ++ r x ++ ", " ++ dec k
    | Modulo d x k => "rem.u32 " ++ r d ++ ", " ++ r x ++ ", " ++ dec k
    | Scale d x k => "mul.wide.u32 " ++ a d ++ ", " ++ r x ++ ", " ++ dec k
    | Base d x => "add.u64 " ++ a d ++ ", %a0, " ++ a x
    | Read fp d x off => "ld.global." ++ fmt fp ++ reg fp d ++ ", " ++ addr x off
    | Sum d x y => "add.u32 " ++ r d ++ ", " ++ r x ++ ", " ++ r y
    | Product d x y => "mul.rn.f32 " ++ f d ++ ", " ++ f x ++ ", " ++ f y
    | Acc d x y => "add.rn.f32 " ++ f d ++ ", " ++ f x ++ ", " ++ f y
    | MaxZero d x => "max.f32 " ++ f d ++ ", " ++ f x ++ ", 0f00000000"
    | Store fp x off v => "st.global." ++ fmt fp ++ addr x off ++ ", " ++ reg fp v
    | Guard _ _ => ""
    end)]
  end.
Definition entry label code :=
  List.app ["    ld.param.u64 %a0, [data];"]
    (List.app (flat_map (render label) code) [label ++ ":"; line "ret"; "}"]).
Definition moduleText :=
  List.app [".version 7.0"; ".target sm_70"; ".address_size 64"; "";
    ".visible .entry vy_add(.param .u64 data) {";
    "    .reg .pred %p;"; "    .reg .b32 %r<7>;"; "    .reg .b64 %a<3>;"]
  (List.app (entry "DONE" vector)
  (List.app [""; ".visible .entry vy_linear(.param .u64 data) {";
    "    .reg .pred %p;"; "    .reg .b32 %r<4>;"; "    .reg .b64 %a<8>;";
    "    .reg .f32 %f<9>;"] (entry "END" linear))).
End Printer.

Definition set {A} (regs : nat -> A) i v := fun j => if Nat.eqb i j then v else regs j.

(* None is a failed check, Some None an inactive lane. Integer indices
   and intermediate byte offsets stay below 2048 on these launches.
   This stronger bound avoids reducing large unary machine limits. *)
Fixpoint execute (code:list ins) (t limit:nat)
  (idx ptr:nat -> nat) (val:nat -> expr) : option trace :=
  match code with
  | [] => None
  | op::rest =>
    let next := execute rest t limit in
    let index := fun d n => if n <? 2048 then next (set idx d n) ptr val else None in
    let address := fun d n => if n <? 2048 then next idx (set ptr d n) val else None in
    let bind := fun d v => next idx ptr (set val d v) in
    match op with
    | Block d => index d (t/64)
    | Thread d => index d (t mod 64)
    | Mad d x k y => index d (idx x*k + idx y)
    | Guard x k => if idx x <? k then next idx ptr val else Some None
    | Quot d x k => if k =? 0 then None else index d (idx x/k)
    | Modulo d x k => if k =? 0 then None else index d (idx x mod k)
    | Scale d x k => address d (idx x*k)
    | Base d x => address d (ptr x)
    | Read _ d x off =>
        let v := Load (ptr x+off) in
        if safe limit v then bind d v else None
    | Sum d x y => bind d (Plus32 (val x) (val y))
    | Product d x y => bind d (FMul (val x) (val y))
    | Acc d x y => bind d (FAdd (val x) (val y))
    | MaxZero d x => bind d (Relu (val x))
    | Store _ x off v =>
        match rest with [] => Some (Some (ptr x+off,val v)) | _ => None end
    end
  end.

Definition runLane code start t :=
  execute code t start (fun _ => 0) (fun _ => 0) (fun _ => Load start).
Definition device code start t :=
  match runLane code start t with Some w => w | None => None end.
Definition defined code start t :=
  match runLane code start t with Some _ => true | None => false end.

Theorem no_fault :
  forallb (defined vector 1048) (seq 0 192) = true /\
  forallb (defined linear 84) (seq 0 64) = true.
Proof. split; vm_compute; reflexivity. Qed.
Theorem vector_correct : correct (device vector 1048) 192 1048 131 addSpec.
Proof. constructor; [lia|reflexivity|vm_compute; reflexivity|vm_compute; reflexivity]. Qed.
Theorem linear_correct : correct (device linear 84) 64 84 15 denseSpec.
Proof. constructor; [lia|reflexivity|vm_compute; reflexivity|vm_compute; reflexivity]. Qed.

Theorem add_lowering ts m i fuel :
  Permutation ts (seq 0 192) -> i < 131 ->
  descend 1 (sourceAdd (m (4*i)) (m (4*(131+i)))) [] (3+fuel) =
  Some (Scalar (launch (device vector 1048) N.mul N.add (fun x=>x) ts m (1048+4*i)),fuel).
Proof.
  intros P B. rewrite (proj1 (complete _ _ _ _ _ vector_correct _ _ _ ts m P) i B).
  apply scalar_bridge.
Qed.
Theorem dense_lowering mul add relu ts m i :
  Permutation ts (seq 0 64) -> i < 15 ->
  let x j := m (4*j) in let row := 2*(i/5) in let c := i mod 5 in
  launch (device linear 84) mul add relu ts m (84+4*i) =
    relu (add (add (mul (x row) (x (6+c))) (mul (x (row+1)) (x (11+c)))) (x (16+c))).
Proof.
  intros P B. exact (proj1 (complete _ _ _ _ _ linear_correct mul add relu ts m P) i B).
Qed.

Print Assumptions no_fault.
Print Assumptions vector_correct.
Print Assumptions linear_correct.
Print Assumptions add_lowering.
Print Assumptions dense_lowering.

Local Open Scope bool_scope.
(* Check register initialization for the straight-line path, including
   instructions after the early return. In vector, r0..r2 hold indices
   and r3..r6 hold data. In linear the data registers are separate. *)
Fixpoint initialized (fp:bool) (code:list ins) (idx ptr val:nat -> bool) : bool :=
  let mark := fun r d => set r d true in
  let dataReg := fun d => if fp then d <? 9 else (3 <=? d) && (d <? 7) in
  match code with
  | [] => false
  | op::rest =>
    let next := initialized fp rest in
    let index := fun d => (d <? 3) && next (mark idx d) ptr val in
    let address := fun d => (0 <? d) && (d <? (if fp then 8 else 3)) &&
                            next idx (mark ptr d) val in
    let bind := fun d => dataReg d && next idx ptr (mark val d) in
    match op with
    | Block d | Thread d => index d
    | Mad d x _ y => idx x && idx y && index d
    | Guard x _ => idx x && next idx ptr val
    | Quot d x _ | Modulo d x _ => idx x && index d
    | Scale d x _ => idx x && address d
    | Base d x => ptr x && address d
    | Read ty d x _ => Bool.eqb ty fp && ptr x && bind d
    | Sum d x y => negb fp && val x && val y && bind d
    | Product d x y | Acc d x y => fp && val x && val y && bind d
    | MaxZero d x => fp && val x && bind d
    | Store ty x _ v => Bool.eqb ty fp && ptr x && val v &&
                        match rest with [] => true | _ => false end
    end
  end%bool.
Definition registers fp code :=
  initialized fp code (fun _=>false) (fun _=>false) (fun _=>false).
Theorem register_check :
  registers false vector = true /\ registers true linear = true.
Proof. split; reflexivity. Qed.

Theorem grid blocks t :
  t < blocks * 64 <->
  exists! p : nat * nat,
    fst p < blocks /\ snd p < 64 /\ t = fst p*64 + snd p.
Proof.
  split.
  - intros B. destruct (dense_coordinates blocks 64 t B) as [_ [I [J E]]].
    exists (t/64,t mod 64). split; [exact (conj I (conj J E))|].
    intros [x y] H. cbn [fst snd] in H. f_equal; lia.
  - intros [[x y] [H _]]. cbn [fst snd] in H. lia.
Qed.
Print Assumptions register_check.
Print Assumptions grid.
