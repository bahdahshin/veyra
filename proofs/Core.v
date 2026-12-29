From Coq Require Import List NArith Lia.
Require Import Replay.
Import ListNotations.

Definition number (x : N) := Return (Scalar x).
Definition truth (b : bool) := number (if b then 1%N else 0%N).
Definition scalar (t : tree) (k : N -> tree) :=
  Bind t (fun v => match v with Scalar n => k n | _ => Trap 0 end).
Definition cond (x yes no : tree) :=
  scalar x (fun n => match n with 0%N => no | 1%N => yes | _ => Trap 0 end).
Definition readByte (site : nat) (a i : tree) :=
  Bind a (fun v => match v with
    | Buffer bs => scalar i (fun n =>
        if N.ltb n (N.of_nat (length bs)) then match nth_error bs (N.to_nat n) with
        | Some b => number b | None => Trap site end else Trap site)
    | _ => Trap site end).

Inductive op := Add | Sub | Mul | Div | Rem | Eq | Ne | Lt | Le | Gt | Ge | And | Or.
Definition binary (o : op) (width : N) (site : nat) (r : tree) (v : value) :=
  match v with
  | Scalar x =>
    match o with
    | And => if N.eqb x 0 then number 0 else r
    | Or => if N.eqb x 1 then number 1 else r
    | _ => scalar r (fun y =>
        let m := (2 ^ width)%N in
        match o with
        | Add => number ((x + y) mod m)
        | Sub => number ((x + m - y) mod m)
        | Mul => number ((x * y) mod m)
        | Div => if N.eqb y 0 then Trap site else number (x / y)
        | Rem => if N.eqb y 0 then Trap site else number (x mod y)
        | Eq => truth (N.eqb x y) | Ne => truth (negb (N.eqb x y))
        | Lt => truth (N.ltb x y) | Le => truth (N.leb x y)
        | Gt => truth (N.ltb y x) | Ge => truth (N.leb y x)
        | _ => Trap site
        end)
    end
  | _ => Trap site
  end.

(* The production evaluator descends the left spine first, charging
   visits and collecting continuations. Replay invokes the recursive
   rule instead. A frame closes over the operator, right subtree at
   its original depth, source location and width. *)
Inductive spine :=
| Operand (x : tree)
| Binary (depth : nat) (left : spine) (frame : value -> tree).

Fixpoint recursive x :=
  match x with
  | Operand a => a
  | Binary d l k => Visit d (Bind (recursive l) k)
  end.

Fixpoint unwind (limit : nat) (pending : list (value -> tree))
    (result : option (value * nat)) :=
  match pending, result with
  | [],_ => result
  | k::ks,Some (v,fuel) => unwind limit ks (run limit (k v) fuel)
  | _,None => None
  end.

Fixpoint descend limit x pending fuel :=
  match x with
  | Operand a => unwind limit pending (run limit a fuel)
  | Binary d l k =>
    match fuel with
    | 0 => None
    | S f => if Nat.leb d limit then descend limit l (k::pending) f else None
    end
  end.

Lemma unwind_failed d ks : unwind d ks None = None.
Proof. destruct ks; reflexivity. Qed.

Theorem left_spine d x : forall ks fuel,
  descend d x ks fuel = unwind d ks (run d (recursive x) fuel).
Proof.
  induction x as [a|level l IH k]; intros ks fuel; [reflexivity|].
  destruct fuel; cbn [descend recursive run]; [now rewrite unwind_failed|].
  destruct (Nat.leb level d); [|now rewrite unwind_failed].
  rewrite IH. destruct (run d (recursive l) fuel) as [[v f]|];
    cbn [unwind]; [reflexivity|now rewrite unwind_failed].
Qed.

Corollary iterative_exact d x fuel v unused :
  descend d x [] fuel = Some (v,unused) <->
  exists n, meaning d (recursive x) = Some (v,n) /\ fuel = n + unused.
Proof. rewrite left_spine. apply fuel_refinement. Qed.

Print Assumptions iterative_exact.

(* In particular, no truncation of the source index is permitted. *)
Theorem read_exact d site bs i fuel :
  run d (readByte site (Return (Buffer bs)) (number i)) fuel =
  match nth_error bs (N.to_nat i) with
  | Some b => Some (Scalar b, fuel)
  | None => None
  end.
Proof.
  unfold readByte, scalar, number. cbn [run].
  destruct (N.ltb i (N.of_nat (length bs))) eqn:cmp.
  - destruct (nth_error bs (N.to_nat i)); reflexivity.
  - apply N.ltb_ge in cmp.
    assert (C : length bs <= N.to_nat i) by lia.
    rewrite (proj2 (nth_error_None bs _) C). reflexivity.
Qed.

Lemma ordered_bind d a b f :
  run d a f = None -> run d (Bind a b) f = None.
Proof. cbn [run]. intros E. now rewrite E. Qed.

Theorem short_circuit d w site r fuel :
  run d (binary And w site r (Scalar 0)) fuel = Some (Scalar 0%N,fuel) /\
  run d (binary Or w site r (Scalar 1)) fuel = Some (Scalar 1%N,fuel).
Proof. split; reflexivity. Qed.

Theorem zero_divisor d w site x fuel :
  run d (binary Div w site (number 0) (Scalar x)) fuel = None /\
  run d (binary Rem w site (number 0) (Scalar x)) fuel = None.
Proof. split; reflexivity. Qed.

Print Assumptions read_exact.
Print Assumptions ordered_bind.
Print Assumptions short_circuit.
Print Assumptions zero_divisor.
