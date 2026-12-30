(* A second typing judgment for the pure core, on trees with and without
   inferred annotations. A name is an index into an injective symbol table. *)
From Coq Require Import List Bool Arith NArith.
Import ListNotations.

Inductive ty :=
| Boolean | U8 | U32 | Bytes (n : nat) | Arrow (args : list ty) (result : ty).

Fixpoint decideTy (x y : ty) : {x=y}+{x<>y}.
Proof. decide equality; [apply Nat.eq_dec|apply list_eq_dec; apply decideTy]. Defined.
Definition same x y := if decideTy x y then true else false.
Definition context := nat -> option ty.
Definition extend (g : context) x t : context :=
  fun y => if Nat.eqb x y then Some t else g y.

(* Group operators by their typing rule, independently of evaluation. *)
Inductive form :=
| Literal (kind : ty) (n : N) | Name (x : nat)
| ArrayLit | Conditional | Negation | Logic | Equality | Ordering | Arithmetic
| Index | Apply.

Definition rule (g : context) (f : form) (ts : list ty) : option ty :=
  match f, ts with
  | Literal Boolean n, [] => if N.ltb n 2 then Some Boolean else None
  | Literal U8 n, [] => if N.ltb n 256 then Some U8 else None
  | Literal U32 n, [] => if N.ltb n 4294967296 then Some U32 else None
  | Name x, [] => g x
  | ArrayLit, _ =>
      if (1 <=? length ts) && (length ts <=? 256) && forallb (same U8) ts
      then Some (Bytes (length ts)) else None
  | Conditional, [Boolean; a; b] => if same a b then Some a else None
  | Negation, [Boolean] | Logic, [Boolean; Boolean]
  | Equality, [Boolean; Boolean] | Equality, [U8; U8] | Equality, [U32; U32]
  | Ordering, [U8; U8] | Ordering, [U32; U32] => Some Boolean
  | Arithmetic, [U8; U8] => Some U8
  | Arithmetic, [U32; U32] => Some U32
  | Index, [Bytes _; U32] => Some U8
  | Apply, Arrow args ret :: actual =>
      if list_eq_dec decideTy args actual then Some ret else None
  | _, _ => None
  end.

Inductive raw :=
| Node (f : form) (xs : list raw)
| Local (x : nat) (rhs body : raw).
Inductive typed :=
| Ann (f : form) (xs : list typed) (t : ty)
| Bound (x : nat) (rhs body : typed) (t : ty).
Definition root e := match e with Ann _ _ t | Bound _ _ _ t => t end.
Fixpoint erase (e : typed) : raw :=
  match e with
  | Ann f xs _ => Node f (map erase xs)
  | Bound x a b _ => Local x (erase a) (erase b)
  end.

Fixpoint traverse {A B} (f : A -> option B) (xs : list A) : option (list B) :=
  match xs with
  | [] => Some []
  | x::rest => match f x, traverse f rest with
               | Some y, Some ys => Some (y::ys)
               | _,_ => None end
  end.

(* Height counts nodes including the root, so depth 0..768 means 769. *)
Fixpoint annotate (height : nat) (g : context) (e : raw) : option typed :=
  match height with
  | 0 => None
  | S h =>
    match e with
    | Node f xs =>
      match traverse (annotate h g) xs with
      | Some ys => option_map (Ann f ys) (rule g f (map root ys))
      | None => None end
    | Local x a b =>
      match g x, annotate h g a with
      | None, Some v =>
        match annotate h (extend g x (root v)) b with
        | Some w => Some (Bound x v w (root w))
        | None => None end
      | _,_ => None end
    end
  end.

(* Local proof obligations for an already annotated tree. *)
Inductive derives : nat -> context -> typed -> Prop :=
| DNode h g f xs t :
    Forall (derives h g) xs ->
    rule g f (map root xs) = Some t ->
    derives (S h) g (Ann f xs t)
| DLocal h g x a b :
    g x = None ->
    derives h g a ->
    derives h (extend g x (root a)) b ->
    derives (S h) g (Bound x a b (root b)).

Lemma traverse_iff {A B} (f : A -> option B) xs ys :
  traverse f xs = Some ys <-> Forall2 (fun x y => f x = Some y) xs ys.
Proof.
  revert ys. induction xs as [|x xs IH]; intros ys; simpl.
  - split; intros E; inversion E; auto.
  - split.
    + destruct (f x) eqn:X; [|discriminate].
      destruct (traverse f xs) eqn:T; intros E; inversion E; subst.
      constructor; [assumption|apply IH; reflexivity].
    + intros E. inversion E; subst.
      match goal with
      | H : f x = Some _, K : Forall2 _ xs _ |- _ =>
          apply IH in K; rewrite H, K; reflexivity
      end.
Qed.

(* Relate traversal of the unannotated inputs to the full annotated
   list. This covers both function argument and buffer element lists. *)
Lemma children h g
    (IH : forall env x y, annotate h env x = Some y <->
                            x = erase y /\ derives h env y) :
  forall xs ys, traverse (annotate h g) xs = Some ys <->
    xs = map erase ys /\ Forall (derives h g) ys.
Proof.
  intros xs ys. rewrite traverse_iff. split.
  - induction 1 as [|x y xs ys H _ [E F]].
    + split; constructor.
    + apply IH in H. destruct H as [-> D]. subst. split; [reflexivity|now constructor].
  - intros [-> F]. induction F; simpl; constructor; auto. apply IH; auto.
Qed.

Theorem annotation_iff h : forall g x y,
    annotate h g x = Some y <-> x = erase y /\ derives h g y.
Proof.
  induction h as [|h IH]; intros g x y; split.
  - discriminate.
  - intros [_ H]. inversion H.
  - destruct x as [f xs|n a b]; cbn [annotate].
    + destruct (traverse (annotate h g) xs) as [ys|] eqn:C; [|discriminate].
      destruct (rule g f (map root ys)) as [t|] eqn:R; [|discriminate].
      intros E. inversion E; subst.
      apply (children h g IH) in C. destruct C as [-> D].
      split; [reflexivity|now constructor].
    + destruct (g n) eqn:F; [discriminate|].
      destruct (annotate h g a) as [v|] eqn:A; [|discriminate].
      destruct (annotate h (extend g n (root v)) b) as [w|] eqn:B; [|discriminate].
      intros E. inversion E; subst. apply IH in A. apply IH in B.
      destruct A as [-> X], B as [-> Y]. split; [reflexivity|now constructor].
  - intros [-> D]. inversion D; subst; cbn [erase annotate].
    + match goal with
      | H : Forall _ ?xs, T : rule _ _ _ = Some _ |- _ =>
        rewrite (proj2 (children h g IH _ xs) (conj eq_refl H)), T; reflexivity
      end.
    + match goal with
      | F : g ?n = None, A : derives h g ?a, B : derives h _ ?b |- _ =>
        rewrite F, (proj2 (IH _ _ _) (conj eq_refl A)),
                   (proj2 (IH _ _ _) (conj eq_refl B)); reflexivity
      end.
Qed.

Corollary unique_annotations h g a b :
  derives h g a -> derives h g b -> erase a = erase b -> a = b.
Proof.
  intros A B E.
  pose proof (proj2 (annotation_iff h g (erase a) a) (conj eq_refl A)) as X.
  pose proof (proj2 (annotation_iff h g (erase a) b) (conj E B)) as Y.
  congruence.
Qed.

Definition valid (g : context) (y : typed) :=
  annotate 769 g (erase y) = Some y.
Corollary check_derivation g y : valid g y <-> derives 769 g y.
Proof. unfold valid. rewrite annotation_iff. tauto. Qed.

Print Assumptions annotation_iff.
Print Assumptions unique_annotations.
Print Assumptions check_derivation.

(* Function arguments are installed in a local copy, never in the environment
   seen by a subsequent declaration. Binder width is measured in bits. *)
Definition empty : context := fun _ => None.
Fixpoint params (g : context) (xs : list (nat * ty)) :=
  match xs with
  | [] => Some g
  | (n,t)::rest =>
      match g n with
      | Some _ => None
      | None => params (extend g n t) rest
      end
  end.
Fixpoint width (ts : list ty) :=
  match ts with
  | [] => 0
  | Boolean::xs => 1 + width xs
  | U8::xs => 8 + width xs
  | _ => 17
  end.

Record decl := Decl {
  name : nat;
  proof : bool;
  args : list (nat * ty);
  result : ty;
  source : raw;
  annotated : typed
}.
Definition signature d := map snd (args d).
Definition next g d :=
  if proof d then g else extend g (name d) (Arrow (signature d) (result d)).
Definition allowed d :=
  if proof d then same (result d) Boolean && (width (signature d) <=? 16)
  else true.

(* Each declaration must be checked in exactly the environment produced
   by preceding declarations. Proof names are reserved but never callable. *)
Inductive program : context -> list nat -> list decl -> Prop :=
| Empty g names : program g names []
| More g names d ds local :
    ~ In (name d) names ->
    params g (args d) = Some local ->
    allowed d = true ->
    source d = erase (annotated d) ->
    derives 769 local (annotated d) ->
    root (annotated d) = result d ->
    program (next g d) (name d::names) ds ->
    program g names (d::ds).

(* Build the proof by computation on exported raw and annotated trees.
   Never infer a type using an annotation from the Rust output. *)
Lemma declaration_step g names d ds local :
    ~ In (name d) names ->
    params g (args d) = Some local ->
    allowed d = true ->
    annotate 769 local (source d) = Some (annotated d) ->
    root (annotated d) = result d ->
    program (next g d) (name d::names) ds ->
    program g names (d::ds).
Proof.
  intros fresh scope ok checked ret tail.
  apply annotation_iff in checked. destruct checked.
  now apply More with (local:=local).
Qed.

Lemma names_unique g names ds :
  program g names ds ->
  NoDup names -> NoDup (rev (map name ds) ++ names).
Proof.
  induction 1; intros N; [assumption|].
  cbn [map rev]. rewrite <- app_assoc. apply IHprogram. now constructor.
Qed.

Lemma proof_invisible g d : proof d = true -> next g d = g.
Proof. unfold next; intros H; now rewrite H. Qed.

Example reject_shadow :
  annotate 769 (extend empty 1 U8) (Local 1 (Node (Literal U8 0) []) (Node (Name 1) [])) = None.
Proof. reflexivity. Qed.
Example reject_dead_branch :
  annotate 769 empty (Node Conditional
    [Node (Literal Boolean 1) []; Node (Literal U8 0) []; Node (Name 99) []]) = None.
Proof. reflexivity. Qed.
Example reject_oversize :
  annotate 769 empty (Node ArrayLit (repeat (Node (Literal U8 0) []) 257)) = None.
Proof. vm_compute. reflexivity. Qed.
Example reject_bad_call :
  annotate 769 (extend empty 0 (Arrow [U8] U32))
    (Node Apply [Node (Name 0) []; Node (Literal U32 1) []]) = None.
Proof. reflexivity. Qed.

Print Assumptions declaration_step.
Print Assumptions names_unique.
Print Assumptions proof_invisible.

(* The frontend admits at most sixteen bits of domain. Relate that
   decision to the mixed-radix proof, including reversed parameter order. *)
Require Replay.
From Coq Require Import Lia.

Definition asBinder (t : ty) :=
  match t with
  | Boolean => Some Replay.Bit
  | U8 => Some Replay.Byte
  | _ => None
  end.

Lemma size_concat xs ys :
  Replay.size (xs ++ ys) = Replay.size xs * Replay.size ys.
Proof.
  induction xs; cbn [app Replay.size].
  - now rewrite Nat.mul_1_l.
  - rewrite IHxs. now rewrite Nat.mul_assoc.
Qed.

Lemma domain_width ts bs :
  traverse asBinder ts = Some bs ->
  Replay.size (rev bs) = 2 ^ width ts.
Proof.
  rewrite traverse_iff. induction 1 as [|t b ts bs E _ IH].
  - reflexivity.
  - cbn [rev]. rewrite size_concat, IH.
    destruct t; cbn [asBinder] in E; inversion E; subst;
      cbn [width]; rewrite Nat.pow_add_r, Nat.mul_comm; reflexivity.
Qed.

Lemma admitted_shape ts :
  width ts <= 16 -> exists bs, traverse asBinder ts = Some bs.
Proof.
  induction ts as [|t ts IH]; intros B.
  - exists []. reflexivity.
  - destruct t; cbn [width] in B; try lia;
      destruct (IH ltac:(lia)) as [bs E]; cbn [traverse asBinder];
      rewrite E; eexists; reflexivity.
Qed.

Theorem admitted_replay_domain d :
  proof d = true -> allowed d = true ->
  exists bs, traverse asBinder (signature d) = Some bs /\
    Replay.size (rev bs) <= 2^16 /\
    NoDup (Replay.schedule (rev bs)) /\
    (forall xs, In xs (Replay.schedule (rev bs)) <-> Replay.legal (rev bs) xs).
Proof.
  intros P. unfold allowed. rewrite P, Bool.andb_true_iff, Nat.leb_le.
  intros [_ B]. destruct (admitted_shape _ B) as [bs E].
  exists bs. split; [assumption|]. split.
  - rewrite (domain_width _ _ E). apply Nat.pow_le_mono_r; lia.
  - split; [apply Replay.unique|apply Replay.coverage].
Qed.

Print Assumptions admitted_replay_domain.
