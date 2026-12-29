From Coq Require Import List Arith NArith Lia Permutation.
Require Import Replay Core Gpu Ptx.
Import ListNotations.

(* The reverse gate in BAH-157. Its source proof uses a single incoming
   value. This evaluator lemma quantifies over every incoming word. *)
Definition reverseGate active incoming :=
  Visit 0 (cond (Visit 1 (truth active)) (Visit 1 (number incoming)) (Visit 1 (number 0))).
Theorem reverse_gate active incoming fuel :
  run 1 (reverseGate active incoming) (3+fuel) =
    Some (Scalar (if active then incoming else 0%N),fuel).
Proof. destruct active; reflexivity. Qed.

Section Tiles.
Variables x g : nat -> N.
Variables zero one : N.
Variables mul add : N -> N -> N.
Variable relu : N -> N.

(* The host pads the transposed feature matrix and the bias row to
   four columns. Each launch sees two columns and two gradient rows. *)
Definition columns :=
  [x 0; x 2; x 4; zero; x 1; x 3; x 5; zero; one; one; one; zero].
Definition tile r : mem := fun p =>
  let j := p/4 in
  if j <? 6 then nth (j/2*4+r+j mod 2) columns zero
  else let k := j-6 in if k <? Nat.min (15-r*5) 10 then g (r*5+k) else zero.
Definition partial r ts i :=
  launch (device linear 84) mul add relu ts (tile r) (84+4*i).
Definition term i r :=
  mul (if i <? 10 then x (2*r+i/5) else one) (g (5*r+i mod 5)).

(* Keep all padding, bias, ReLU and rounding operations explicit. *)
Theorem reverse_tiles ts us i :
  Permutation ts (seq 0 64) -> Permutation us (seq 0 64) -> i < 15 ->
  (partial 0 ts i,partial 2 us i) =
    (relu (add (add (term i 0) (term i 1)) zero),
     relu (add (add (term i 2) (mul zero zero)) zero)).
Proof.
  intros T U B. unfold partial.
  rewrite (dense_lowering _ _ _ _ _ _ T B), (dense_lowering _ _ _ _ _ _ U B).
  do 15 (destruct i; [reflexivity|]). lia.
Qed.

(* Numerical premises are local to the actual products and partials.
   No unrestricted floating-point associativity or finite closure. *)
Theorem reverse_accumulation ts us i :
  Permutation ts (seq 0 64) -> Permutation us (seq 0 64) -> i < 15 ->
  let a := add (term i 0) (term i 1) in let b := term i 2 in
  mul zero zero = zero ->
  add a zero = a -> add zero a = a -> add b zero = b ->
  relu a = a -> relu b = b ->
  add (add zero (partial 0 ts i)) (partial 2 us i) = add a b.
Proof.
  intros T U B a b Z R L D A F.
  pose proof (reverse_tiles ts us i T U B) as E. injection E as H K.
  fold a b in H,K. now rewrite H,K,Z,R,D,D,A,F,L.
Qed.
End Tiles.
Print Assumptions reverse_gate.
Print Assumptions reverse_tiles.
Print Assumptions reverse_accumulation.

Require Import Typing GateUnit.
(* Interpret just the raw fragment needed by the exported gate. An
   unsupported subexpression rejects the derivation even in a dead arm. *)
Fixpoint gateTree (active:bool) (incoming:N) (d:nat) (e:raw) : option tree :=
  match e with
  | Node (Name 1) [] => Some (Visit d (truth active))
  | Node (Name 2) [] => Some (Visit d (number incoming))
  | Node (Literal U32 n) [] => Some (Visit d (number n))
  | Node Conditional [c;x;y] =>
      match gateTree active incoming (S d) c, gateTree active incoming (S d) x,
            gateTree active incoming (S d) y with
      | Some test, Some yes, Some no => Some (Visit d (cond test yes no))
      | _,_,_ => None
      end
  | _ => None
  end.

Theorem exported_gate :
  program empty [] unit0 /\
  exists d rest, unit0 = d::rest /\ proof d = false /\
    args d = [(1,Boolean);(2,U32)] /\ result d = U32 /\
    forall active incoming fuel,
      option_map (fun t => run 1 t (3+fuel)) (gateTree active incoming 0 (source d)) =
      Some (Some (Scalar (if active then incoming else 0%N),fuel)).
Proof.
  split; [exact checked0|]. eexists _,_. split; [reflexivity|].
  repeat split. intros. destruct active; reflexivity.
Qed.
Print Assumptions exported_gate.
