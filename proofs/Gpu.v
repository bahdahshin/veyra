From Coq Require Import List Arith NArith Lia Permutation.
Require Import Replay Core.
Import ListNotations.

(* Byte offsets relative to the aligned allocation. A memory cell holds
   the word beginning at an aligned address. No unaligned accesses. *)
Inductive expr :=
| Load (addr : nat)
| Plus32 (x y : expr)
| FMul (x y : expr)
| FAdd (x y : expr)
| Relu (x : expr).
Definition trace := option (nat * expr).
Definition word i := Load (4*i).
Definition addSpec i := Plus32 (word i) (word (131+i)).
Definition denseSpec i :=
  let r := i/5 in let c := i mod 5 in
  Relu (FAdd (FAdd (FMul (word (2*r)) (word (6+c)))
                  (FMul (word (2*r+1)) (word (6+5+c)))) (word (16+c))).
Definition spec start count body i : trace :=
  if i <? count then Some (start+4*i, body i) else None.

Fixpoint safe (limit : nat) e :=
  match e with
  | Load a => (a mod 4 =? 0) && (a+4 <=? limit)
  | Plus32 x y | FMul x y | FAdd x y => safe limit x && safe limit y
  | Relu x => safe limit x
  end%bool.

Record correct (device : nat -> trace) (lanes start count : nat) (body : nat -> expr) : Prop := {
  covered : count <= lanes;
  aligned : start mod 4 = 0;
  translated : map device (seq 0 lanes) = map (spec start count body) (seq 0 lanes);
  reads : forallb (fun i => safe start (body i)) (seq 0 count) = true
}.

Section Execution.
Variable device : nat -> trace.
Variables lanes start count : nat.
Variable body : nat -> expr.
Hypothesis C : correct device lanes start count body.

Lemma lane i : i < lanes -> device i = spec start count body i.
Proof.
  intros B. assert (I : In i (seq 0 lanes)) by (apply in_seq; lia).
  pose proof (translated _ _ _ _ _ C) as E.
  generalize dependent (seq 0 lanes). induction l as [|j l IH]; [contradiction|].
  intros [->|H] E; inversion E; auto.
Qed.

Theorem unique_store i : i < count ->
  exists! t, t < lanes /\ device t = Some (start+4*i,body i).
Proof.
  intros H. pose proof (covered _ _ _ _ _ C).
  exists i. split.
  - split; [lia|]. rewrite lane by lia. unfold spec. now rewrite (proj2 (Nat.ltb_lt _ _) H).
  - intros t [B E]. rewrite lane in E by assumption. unfold spec in E.
    destruct (t <? count); inversion E; lia.
Qed.

Theorem access t a e : t < lanes -> device t = Some (a,e) ->
  a mod 4 = 0 /\ start <= a /\ a+4 <= start+4*count /\ safe start e = true.
Proof.
  intros H E. rewrite lane in E by assumption. unfold spec in E.
  destruct (t <? count) eqn:B; inversion E; subst. apply Nat.ltb_lt in B.
  repeat split; try lia.
  - change ((start + 4*t) mod 4 = 0). rewrite Nat.mul_comm, Nat.mod_add by lia. exact (aligned _ _ _ _ _ C).
  - apply (proj1 (forallb_forall _ _) (reads _ _ _ _ _ C) t). apply in_seq. lia.
Qed.

Variables mul add : N -> N -> N.
Variable relu : N -> N.
Definition mem := nat -> N.
Fixpoint eval (m : mem) e : N :=
  match e with
  | Load a => m a
  | Plus32 x y => ((eval m x + eval m y) mod 4294967296)%N
  | FMul x y => mul (eval m x) (eval m y)
  | FAdd x y => add (eval m x) (eval m y)
  | Relu x => relu (eval m x)
  end.
Definition step t (m : mem) : mem :=
  match device t with
  | None => m
  | Some (a,e) => fun p => if p =? a then eval m e else m p
  end.
Definition launch ts (m : mem) := fold_right step m ts.
Definition legal ts := forall t, In t ts -> t < lanes.

Theorem unchanged ts m p : legal ts ->
  p < start \/ start+4*count <= p -> launch ts m p = m p.
Proof.
  intros L B. induction ts as [|t ts IH]; [reflexivity|].
  change (step t (launch ts m) p = m p). unfold step.
  specialize (IH (fun j J => L j (or_intror J))).
  destruct (device t) as [[a e]|] eqn:E; [|assumption].
  destruct (access _ _ _ (L t (or_introl eq_refl)) E) as [_ [A [D _]]].
  rewrite (proj2 (Nat.eqb_neq p a) ltac:(lia)). assumption.
Qed.

Lemma stable ts m e : legal ts -> safe start e = true ->
  eval (launch ts m) e = eval m e.
Proof.
  intros L. induction e; cbn.
  { rewrite Bool.andb_true_iff, Nat.leb_le. intros. apply unchanged; [assumption|lia]. }
  all: try rewrite Bool.andb_true_iff.
  all: intuition congruence.
Qed.

Lemma present ts m i : legal ts -> In i ts -> i < count ->
  launch ts m (start+4*i) = eval m (body i).
Proof.
  induction ts as [|t ts IH]; [intros L I; inversion I|].
  intros L I B. assert (K : legal ts) by (intros j J; apply L; now right).
  change (step t (launch ts m) (start+4*i) = eval m (body i)). unfold step.
  rewrite lane by (apply L; now left). unfold spec.
  destruct (Nat.eq_dec i t) as [->|D].
  - rewrite (proj2 (Nat.ltb_lt _ _) B), Nat.eqb_refl. apply stable; [assumption|].
    apply (proj1 (forallb_forall _ _) (reads _ _ _ _ _ C) t). apply in_seq. lia.
  - specialize (IH K ltac:(destruct I; congruence) B).
    destruct (t <? count); [rewrite (proj2 (Nat.eqb_neq (start+4*i) (start+4*t)) ltac:(lia))|]; assumption.
Qed.

Theorem complete ts m : Permutation ts (seq 0 lanes) ->
  (forall i, i < count -> launch ts m (start+4*i) = eval m (body i)) /\
  (forall p, p < start \/ start+4*count <= p -> launch ts m p = m p).
Proof.
  intros P. assert (L : legal ts).
  { intros t I. apply (Permutation_in t P) in I. apply in_seq in I. lia. }
  split; [|intros; now apply unchanged].
  intros i B. apply present; auto. apply (Permutation_in i (Permutation_sym P)).
  apply in_seq. pose proof (covered _ _ _ _ _ C). lia.
Qed.
End Execution.

(* The source result includes all three expression visits. *)
Definition sourceBinary op x y :=
  Binary 0 (Operand (Visit 1 (number x))) (binary op 32 0 (Visit 1 (number y))).
Definition sourceAdd := sourceBinary Add.
Theorem scalar_bridge mul add relu m i fuel :
  descend 1 (sourceAdd (m (4*i)) (m (4*(131+i)))) [] (3+fuel) =
  Some (Scalar (eval mul add relu m (addSpec i)),fuel).
Proof. reflexivity. Qed.

(* The host stride check bounds both products and their sum, even for
   zero strides and non-contiguous views. Empty views have no legal index. *)
Theorem view_bound rows cols sr sc len i j :
  (rows-1)*sr + (cols-1)*sc < len -> i < rows -> j < cols ->
  i*sr < len /\ j*sc < len /\ i*sr + j*sc < len.
Proof. intros. nia. Qed.
Theorem dense_coordinates rows cols idx : idx < rows*cols ->
  0 < cols /\ idx/cols < rows /\ idx mod cols < cols /\
  idx = (idx/cols)*cols + idx mod cols.
Proof.
  intros B. assert (P : cols <> 0) by nia. repeat split; try lia.
  - apply Nat.div_lt_upper_bound; nia.
  - now apply Nat.mod_upper_bound.
  - rewrite Nat.mul_comm. now apply Nat.div_mod.
Qed.

Print Assumptions unique_store.
Print Assumptions access.
Print Assumptions complete.
Print Assumptions scalar_bridge.
Print Assumptions view_bound.
Print Assumptions dense_coordinates.
