(* Case order in evidence::assignment is least-significant binder first.
   Shape and digit lists below are both in that order. *)
From Coq Require Import List Arith Lia NArith Bool.
Import ListNotations.

Inductive binder := Bit | Byte.
Definition base b := match b with Bit => 2 | Byte => 256 end.
Fixpoint size (s : list binder) : nat :=
  match s with [] => 1 | b :: bs => base b * size bs end.
Fixpoint digits (s : list binder) (r : nat) : list nat :=
  match s with
  | [] => []
  | b :: bs => r mod base b :: digits bs (r / base b)
  end.
Fixpoint rank (s : list binder) (xs : list nat) : nat :=
  match s,xs with
  | b::bs,x::ys => x + base b * rank bs ys
  | _,_ => 0
  end.
Definition legal := Forall2 (fun b x => x < base b).
Lemma positive b : 0 < base b.
Proof. destruct b; simpl; lia. Qed.

Theorem decode s r : r < size s ->
  legal s (digits s r) /\ rank s (digits s r) = r.
Proof.
  revert r. induction s as [|b bs IH]; intros r H.
  - simpl in *. split; [constructor|lia].
  - cbn [size] in H. cbn [digits rank].
    pose proof (positive b).
    assert (r / base b < size bs) by (apply Nat.div_lt_upper_bound; lia).
    destruct (IH _ H1) as [L E]. rewrite E.
    split.
    + constructor; [apply Nat.mod_upper_bound; lia|assumption].
    + pose proof (Nat.div_mod r (base b) ltac:(lia)). lia.
Qed.

Theorem encode s xs : legal s xs ->
  rank s xs < size s /\ digits s (rank s xs) = xs.
Proof.
  induction 1 as [|b x bs xs L _ [B E]].
  - simpl; auto.
  - cbn [rank size digits]. pose proof (positive b).
    split; [nia|].
    rewrite (Nat.mul_comm (base b)), Nat.mod_add, Nat.div_add by lia.
    rewrite Nat.mod_small, Nat.div_small by assumption.
    cbn [Nat.add]. now rewrite E.
Qed.

Definition schedule s := map (digits s) (seq 0 (size s)).
Theorem coverage s xs : In xs (schedule s) <-> legal s xs.
Proof.
  unfold schedule. rewrite in_map_iff. split.
  - intros [r [<- H]]. apply in_seq in H. now apply decode.
  - intros H. destruct (encode _ _ H) as [B E].
    exists (rank s xs). split; [assumption|apply in_seq; lia].
Qed.

Theorem unique s : NoDup (schedule s).
Proof.
  assert (aux : forall rs, NoDup rs -> (forall r, In r rs -> r < size s) ->
      NoDup (map (digits s) rs)).
  { intros rs H. induction H as [|r rs N D IH]; intros B; simpl; constructor.
    - intros M. apply in_map_iff in M. destruct M as [q [E I]].
      pose proof (proj2 (decode s r (B r (or_introl eq_refl)))) as R.
      pose proof (proj2 (decode s q (B q (or_intror I)))) as Q.
      rewrite E, R in Q. subst. contradiction.
    - apply IH. intros. apply B. now right. }
  apply aux; [apply seq_NoDup|intros r H; apply in_seq in H; lia].
Qed.

(* Strict sequencing. Bind itself costs nothing. Visit charges one AST
   node, including its depth check. Delayed continuations select branches. *)
Inductive value := Scalar (x : N) | Buffer (xs : list N) | Function (id : nat).
Inductive tree :=
| Return (v : value)
| Trap (site : nat)
| Visit (depth : nat) (body : tree)
| Bind (lhs : tree) (rhs : value -> tree).

(* Big-step partial semantics, with cost measured after success. *)
Fixpoint meaning (limit : nat) (t : tree) : option (value * nat) :=
  match t with
  | Return v => Some (v,0)
  | Trap _ => None
  | Visit depth body =>
      if depth <=? limit then
        match meaning limit body with
        | Some (v,k) => Some (v,S k)
        | None => None end
      else None
  | Bind x f =>
      match meaning limit x with
      | Some (v,k) =>
          match meaning limit (f v) with
          | Some (w,j) => Some (w,k+j)
          | None => None end
      | None => None end
  end.

(* Replay counts down before entering a node. *)
Fixpoint run (limit : nat) (t : tree) (fuel : nat) : option (value * nat) :=
  match t with
  | Return v => Some (v,fuel)
  | Trap _ => None
  | Visit depth body =>
      match fuel with
      | 0 => None
      | S leftOver => if depth <=? limit then run limit body leftOver else None
      end
  | Bind x f =>
      match run limit x fuel with
      | Some (v,k) => run limit (f v) k
      | None => None end
  end.

Theorem fuel_refinement limit t : forall fuel v leftOver,
  run limit t fuel = Some (v,leftOver) <->
  exists cost, meaning limit t = Some (v,cost) /\ fuel = cost + leftOver.
Proof.
  induction t as [w|site|d x IH|x IH f K]; intros fuel v rest; cbn [run meaning].
  - split.
    + intros E. inversion E; subst. exists 0. auto.
    + intros [c [E H]]. inversion E; subst. reflexivity.
  - split; [discriminate|intros [? [H _]]; discriminate].
  - destruct (d <=? limit).
    + destruct fuel as [|fuel].
      * split; [discriminate|]. intros [k [H B]].
        destruct (meaning limit x) as [[w n]|]; inversion H; lia.
      * rewrite IH. split.
        -- intros [c [E B]]. rewrite E. exists (S c). split; [reflexivity|lia].
        -- intros [c [E B]]. destruct (meaning limit x) as [[w n]|] eqn:M;
             inversion E; subst. exists n. split; [auto|lia].
    + destruct fuel; split; try discriminate; intros [? [H _]]; discriminate.
  - split.
    + destruct (run limit x fuel) as [[w rem]|] eqn:M; [|discriminate].
      intros H. apply IH in M. apply K in H.
      destruct M as [a [A B]], H as [b [C D]]. rewrite A, C.
      exists (a+b). split; [reflexivity|lia].
    + intros [c [E B]]. destruct (meaning limit x) as [[w a]|] eqn:M; [|discriminate].
      destruct (meaning limit (f w)) as [[z b]|] eqn:P; inversion E; subst.
      assert (R : run limit x (a+b+rest) = Some (w,b+rest)).
      { apply IH. exists a. split; [reflexivity|lia]. }
      rewrite R. apply K. exists b. auto.
Qed.

Definition checkCase depth budget t cost :=
  (1 <=? cost) && (cost <=? budget) &&
  match run depth t cost with
  | Some (Scalar 1%N, 0) => true
  | _ => false
  end.
Definition good depth budget t cost :=
  1 <= cost <= budget /\ meaning depth t = Some (Scalar 1%N,cost).

Theorem exact depth budget t cost :
  checkCase depth budget t cost = true <-> good depth budget t cost.
Proof.
  unfold checkCase, good. rewrite !Bool.andb_true_iff, !Nat.leb_le.
  split.
  - intros [B E]. split; [assumption|].
    destruct (run depth t cost) as [[v rest]|] eqn:R; [|discriminate].
    destruct v as [n| |]; try discriminate.
    destruct n as [|p]; try discriminate. destruct p; try discriminate.
    destruct rest; try discriminate. apply fuel_refinement in R.
    destruct R as [c [H L]]. now rewrite Nat.add_0_r in L; subst.
  - intros [B H]. split; [assumption|].
    assert (run depth t cost = Some (Scalar 1%N,0)).
    { apply fuel_refinement. exists cost. split; [assumption|lia]. }
    now rewrite H0.
Qed.

Fixpoint checkAll depth budget (ts : list tree) (words : list nat) : bool :=
  match ts,words with
  | [],[] => true
  | t::xs,c::cs => if checkCase depth budget t c
                   then checkAll depth budget xs cs else false
  | _,_ => false
  end.

Theorem replay_iff d b ts cs :
  checkAll d b ts cs = true <-> Forall2 (good d b) ts cs.
Proof.
  revert cs. induction ts as [|t ts IH]; intros [|c cs]; simpl.
  - split; auto; constructor.
  - split; [discriminate|intros H; inversion H].
  - split; [discriminate|intros H; inversion H].
  - split.
    + destruct (checkCase d b t c) eqn:E; [|discriminate].
      intros H. constructor; [now apply exact|now apply IH].
    + intros H. inversion H; subst. apply exact in H3.
      rewrite H3. now apply IH.
Qed.

Theorem unique_costs d b ts xs ys :
  checkAll d b ts xs = true -> checkAll d b ts ys = true -> xs = ys.
Proof.
  rewrite !replay_iff. intros H. revert ys. induction H; intros zs L;
    inversion L; subst; auto.
  destruct H as [_ A]. match goal with
  | P : good _ _ _ _ |- _ => destruct P as [_ B]; rewrite A in B; inversion B; subst
  end. f_equal; auto.
Qed.

Theorem first_failure d b ts cs t c tail more :
  checkAll d b ts cs = true -> checkCase d b t c = false ->
  checkAll d b (ts ++ t::tail) (cs ++ c::more) = false.
Proof.
  rewrite replay_iff. intros H E. induction H; simpl.
  - now rewrite E.
  - apply exact in H. now rewrite H.
Qed.

Record law := Law { shape : list binder; body : list nat -> tree }.
Definition cases p := map (body p) (schedule (shape p)).
Definition obligations ps := flat_map cases ps.

(* Bytes are compared after framing. The list of words is decoded from
   contiguous complete little-endian records; incomplete reads fail upstream. *)
Definition replay d b maxCases (source prefix : list nat) ps cs :=
  if list_eq_dec Nat.eq_dec source prefix then
    match ps with
    | [] => false
    | _ => forallb (fun p => size (shape p) <=? maxCases) ps &&
           checkAll d b (obligations ps) cs
    end
  else false.

Theorem certificate_sound d b m s h ps cs :
  replay d b m s h ps cs = true ->
  s = h /\ ps <> [] /\ length cs = length (obligations ps) /\
  forall p, In p ps -> size (shape p) <= m /\
  forall xs, legal (shape p) xs ->
    exists c, In c cs /\ good d b (body p xs) c.
Proof.
  unfold replay. destruct (list_eq_dec Nat.eq_dec s h); [|discriminate].
  destruct ps as [|p ps]; [discriminate|].
  rewrite Bool.andb_true_iff, forallb_forall, replay_iff.
  intros [B H]. split; [assumption|]. split; [discriminate|].
  split.
  - clear B. remember (obligations (p::ps)) as ts. clear Heqts.
    induction H; simpl; congruence.
  - intros q I. split; [apply Nat.leb_le; now apply B|].
    intros xs L. assert (J : In (body q xs) (obligations (p::ps))).
    { apply in_flat_map. exists q. split; [assumption|].
      apply in_map. now apply coverage. }
    clear I B. remember (obligations (p::ps)) as ts. clear Heqts.
    induction H; [contradiction|]. destruct J as [<-|J].
    + exists y. split; [now left|assumption].
    + destruct (IHForall2 J) as [c [A G]]. exists c. split; [now right|assumption].
Qed.

Print Assumptions unique.
Print Assumptions coverage.
Print Assumptions fuel_refinement.
Print Assumptions exact.
Print Assumptions replay_iff.
Print Assumptions unique_costs.
Print Assumptions first_failure.
Print Assumptions certificate_sound.
