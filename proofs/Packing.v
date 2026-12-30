From Coq Require Import List Arith NArith Lia Permutation.
Require Import Gpu Ptx.
(* A row-major gather with arbitrary host strides, as in adapter::pack.
   Storage bounds are a separate obligation (Gpu.view_bound). *)
Record view := View { data : nat -> N; sr : nat; sc : nat }.
Definition atCell v i j := data v (i * sr v + j * sc v).
Definition gather v rows cols :=
  map (fun i => atCell v (i/cols) (i mod cols)) (seq 0 (rows*cols)).
Definition packed x w b :=
  gather x 3 2 ++ gather w 2 5 ++ gather b 1 5.
Definition initial x w b : mem :=
  fun p => nth (p/4) (packed x w b) 0%N.

Lemma gather_at v rows cols i j :
  i < rows -> j < cols ->
  nth (i*cols+j) (gather v rows cols) 0%N = atCell v i j.
Proof.
  intros A B. unfold gather.
  rewrite (nth_indep _ _ (atCell v (0/cols) (0 mod cols))) by (rewrite map_length, seq_length; nia).
  rewrite map_nth with (d:=0), seq_nth by nia.
  rewrite Nat.add_0_l, Nat.add_comm, Nat.div_add, Nat.mod_add by lia.
  rewrite Nat.div_small, Nat.mod_small by lia. reflexivity.
Qed.
Lemma packed_at x w b i j :
  i < 3 -> j < 5 ->
  let m := initial x w b in
  m (4*(2*i)) = atCell x i 0 /\ m (4*(2*i+1)) = atCell x i 1 /\
  m (4*(6+j)) = atCell w 0 j /\ m (4*(11+j)) = atCell w 1 j /\
  m (4*(16+j)) = atCell b 0 j.
Proof.
  intros I J. unfold initial, packed. cbv zeta.
  assert (X : List.length (gather x 3 2) = 6) by (unfold gather; rewrite map_length, seq_length; reflexivity).
  assert (W : List.length (gather w 2 5) = 10) by (unfold gather; rewrite map_length, seq_length; reflexivity).
  assert (D : forall n, 4*n/4 = n) by (intros; rewrite Nat.mul_comm, Nat.div_mul by lia; reflexivity).
  rewrite !D. repeat split.
  - rewrite app_nth1 by lia. replace (2*i) with (i*2+0) by lia. apply gather_at; lia.
  - rewrite app_nth1 by lia. rewrite Nat.mul_comm. apply gather_at; lia.
  - rewrite app_nth2, app_nth1 by lia. replace (6+j-_) with (0*5+j) by lia. apply gather_at; lia.
  - rewrite app_nth2, app_nth1 by lia. replace (11+j-_) with (1*5+j) by lia. apply gather_at; lia.
  - rewrite app_nth2, app_nth2 by lia. replace (16+j-_-_) with (0*5+j) by lia. apply gather_at; lia.
Qed.

Theorem strided_dense mul add relu ts x w b i :
  Permutation ts (seq 0 64) -> i < 15 ->
  let r := i/5 in let c := i mod 5 in
  launch (device linear 84) mul add relu ts (initial x w b) (84+4*i) =
    relu (add (add (mul (atCell x r 0) (atCell w 0 c))
                   (mul (atCell x r 1) (atCell w 1 c))) (atCell b 0 c)).
Proof.
  intros P B. rewrite dense_lowering by assumption.
  destruct (dense_coordinates 3 5 i B) as [_ [I [J _]]].
  destruct (packed_at x w b _ _ I J) as [A [D [E [F G]]]].
  now rewrite A,D,E,F,G.
Qed.

Theorem address_width (base:N) bytes offset :
  (base mod 4 = 0)%N -> (base + N.of_nat bytes <= 2^64)%N ->
  offset mod 4 = 0 -> offset+4 <= bytes ->
  ((base + N.of_nat offset) mod 4 = 0 /\ base + N.of_nat offset + 3 < 2^64)%N.
Proof.
  intros H B M L. split.
  - rewrite N.add_mod by discriminate. rewrite H.
    change 4%N with (N.of_nat 4). rewrite <- Nat2N.inj_mod, M. reflexivity.
  - lia.
Qed.
Print Assumptions strided_dense.
Print Assumptions address_width.
