From Coq Require Import List Arith Lia.
Require Import Replay.
Import ListNotations.

(* Re-encode the proposed costs and compare the entire byte stream.
   The producer may propose arbitrary costs. No decoding theorem about
   the Rust exporter is needed for the implication below. *)
Fixpoint little (bytes n : nat) : list nat :=
  match bytes with
  | 0 => []
  | S more => n mod 256 :: little more (n/256)
  end.
Definition packetBytes (header costs : list nat) :=
  header ++ flat_map (little 8) costs.

Lemma little_size k n : length (little k n) = k.
Proof. revert n. induction k; intros n; simpl; auto. Qed.

Theorem packet_size h cs :
  length (packetBytes h cs) = length h + 8 * length cs.
Proof.
  unfold packetBytes. rewrite length_app. f_equal.
  induction cs as [|x xs IH]; [reflexivity|].
  cbn [flat_map length]. rewrite length_app, little_size, IH. lia.
Qed.

Definition wire d b m expected bytes ps proposed :=
  if list_eq_dec Nat.eq_dec bytes (packetBytes expected proposed)
  then replay d b m expected (firstn (length expected) bytes) ps proposed
  else false.

Theorem wire_sound d b m h bytes ps cs :
  wire d b m h bytes ps cs = true ->
  bytes = packetBytes h cs /\
  length bytes = length h + 8 * length (obligations ps) /\
  ps <> [] /\ Forall2 (good d b) (obligations ps) cs /\
  forall p, In p ps -> forall xs, legal (shape p) xs ->
    exists c, In c cs /\ good d b (body p xs) c.
Proof.
  unfold wire. destruct (list_eq_dec Nat.eq_dec bytes (packetBytes h cs))
    as [E|]; [|discriminate].
  intros H. destruct (certificate_sound _ _ _ _ _ _ _ H) as [A [B [L G]]].
  split; [exact E|]. split; [now rewrite E, packet_size, L|].
  split; [assumption|]. split.
  - unfold replay in H. destruct (list_eq_dec Nat.eq_dec _ _) in H;
      try discriminate.
    destruct ps; [contradiction|]. apply Bool.andb_true_iff in H.
    apply replay_iff. exact (proj2 H).
  - intros p I. exact (proj2 (G p I)).
Qed.

(* Even an adversarial cache selector cannot choose two distinct
   accepted streams for the same source and proof declarations. *)
Theorem cache_unique d b m h ps a bts xs ys :
  wire d b m h a ps xs = true ->
  wire d b m h bts ps ys = true -> a = bts /\ xs = ys.
Proof.
  intros A B.
  destruct (wire_sound _ _ _ _ _ _ _ A) as [-> [_ [_ [X _]]]].
  destruct (wire_sound _ _ _ _ _ _ _ B) as [-> [_ [_ [Y _]]]].
  apply replay_iff in X. apply replay_iff in Y.
  now rewrite (unique_costs _ _ _ _ _ X Y).
Qed.
Print Assumptions packet_size.
Print Assumptions wire_sound.
Print Assumptions cache_unique.

(* Completeness for any family of successful laws, not just the fixtures.
   Build the transcript from semantic success, without using the checker. *)
Lemma collect d b ts :
  (forall t, In t ts -> exists c, good d b t c) ->
  exists cs, Forall2 (good d b) ts cs.
Proof.
  induction ts as [|t ts IH]; intros H.
  - exists []. constructor.
  - destruct (H t (or_introl eq_refl)) as [c G].
    destruct (IH (fun u U => H u (or_intror U))) as [cs L].
    exists (c::cs). now constructor.
Qed.

Theorem wire_complete d b m h ps :
  ps <> [] ->
  (forall p, In p ps -> size (shape p) <= m /\
    forall xs, legal (shape p) xs -> exists c, good d b (body p xs) c) ->
  exists cs, wire d b m h (packetBytes h cs) ps cs = true.
Proof.
  intros nonempty valid.
  assert (G : forall t, In t (obligations ps) -> exists c, good d b t c).
  { intros t T. apply in_flat_map in T. destruct T as [p [I P]].
    apply in_map_iff in P. destruct P as [xs [<- X]].
    apply (proj2 (valid p I)). now apply coverage. }
  destruct (collect _ _ _ G) as [cs H]. exists cs.
  unfold wire. destruct (list_eq_dec Nat.eq_dec _ _); [|contradiction].
  unfold packetBytes. rewrite firstn_app, Nat.sub_diag, firstn_all.
  cbn [firstn]. rewrite app_nil_r.
  unfold replay. destruct (list_eq_dec Nat.eq_dec h h); [|contradiction].
  destruct ps; [contradiction|]. rewrite Bool.andb_true_iff.
  split; [|now apply replay_iff].
  apply forallb_forall. intros p I. apply Nat.leb_le. exact (proj1 (valid p I)).
Qed.

Corollary corrupted_bytes d b m h ps packet cs changed :
  wire d b m h packet ps cs = true -> packet <> changed ->
  forall proposal, wire d b m h changed ps proposal = false.
Proof.
  intros H N ys. destruct (wire d b m h changed ps ys) eqn:E; [|reflexivity].
  exfalso. apply N. exact (proj1 (cache_unique _ _ _ _ _ _ _ _ _ H E)).
Qed.
Print Assumptions wire_complete.
Print Assumptions corrupted_bytes.
