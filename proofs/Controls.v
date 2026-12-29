From Coq Require Import List NArith.
Require Import Replay Core.
Import ListNotations.

Definition single (t : tree) := [Law [] (fun _ => t)].
Definition packet := replay 768 10 256 [42] [42].
Definition one := Visit 0 (number 1).

Example nonvacuous : packet (single one) [1] = true.
Proof. reflexivity. Qed.
Example wrong_source : replay 768 10 256 [42] [43] (single one) [1] = false.
Proof. reflexivity. Qed.
Example no_proofs : packet [] [] = false.
Proof. reflexivity. Qed.
Example last_false :
  packet [Law [Byte] (fun xs => Visit 0 (truth (Nat.ltb (hd 0 xs) 255)))]
    (repeat 1 256) = false.
Proof. vm_compute. reflexivity. Qed.
Example trap_case : packet (single (Visit 0 (Trap 12))) [1] = false.
Proof. reflexivity. Qed.
Example depth_edge : packet (single (Visit 768 (number 1))) [1] = true.
Proof. reflexivity. Qed.
Example too_deep : packet (single (Visit 769 (number 1))) [1] = false.
Proof. reflexivity. Qed.
Example oversize : replay 768 10 1 [42] [42]
  [Law [Bit] (fun _ => one)] [1;1] = false.
Proof. reflexivity. Qed.
Example oversized_cost : replay 768 1 1 [] [] (single (Visit 0 one)) [2] = false.
Proof. reflexivity. Qed.
Example exhausted : packet (single (Visit 0 one)) [1] = false.
Proof. reflexivity. Qed.
Example missing_case : packet (single one) [] = false.
Proof. reflexivity. Qed.
Example trailing_record : packet (single one) [1;1] = false.
Proof. reflexivity. Qed.
Example leftover : packet (single one) [2] = false.
Proof. reflexivity. Qed.
