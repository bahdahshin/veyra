; Rust layout rules for a repr(C) struct with one field of type [u8; n].
; Addresses here are offsets in a value, independent of its placement.
(set-logic QF_AUFLIA)
(declare-const n Int)
(declare-const i Int)
(declare-const j Int)
(assert (and (<= 1 n) (<= n 256)))
(define-fun in-range ((p Int)) Bool (and (<= 0 p) (< p n)))
(assert (and (in-range i) (in-range j)))
(define-fun byte-size () Int 1)
(define-fun byte-align () Int 1)
(define-fun align-up ((p Int) (a Int)) Int (+ p (mod (- p) a)))
(define-fun field () Int (align-up 0 byte-align))
(define-fun stride () Int byte-size)
(define-fun offset ((p Int)) Int (+ field (* stride p)))
(define-fun size () Int (align-up (+ field (* stride n)) byte-align))

; Induction over the initialized prefix. Track one arbitrary observation
; i, so the induction hypothesis is needed only at that byte.
(declare-const k Int)
(assert (in-range k))
(declare-const source (Array Int Int))
(declare-const before (Array Int Int))
(define-fun element ((p Int)) Int (select source p))
(define-fun after () (Array Int Int) (store before (offset k) (element k)))
(define-fun preserved ((state (Array Int Int)) (count Int)) Bool
  (=> (< i count) (= (select state (offset i)) (element i))))
(assert (preserved before k))

; Feasible singleton, last write at maximum length, and an earlier byte.
(push)
(assert (= n 1))
(check-sat)
(pop)
(push)
(assert (and (= n 256) (= k 255) (= i k)))
(check-sat)
(pop)
(push)
(assert (< i k))
(check-sat)
(pop)

(assert (not (and
  (= size n) (= byte-align 1) (= field 0)
  (= (offset i) i)
  (<= 0 (offset i)) (< (offset i) size)
  (= (< i j) (< (offset i) (offset j)))
  (= (= i j) (= (offset i) (offset j)))
  (preserved before 0)
  (preserved after (+ k 1))
  (=> (= (+ k 1) n) (= (select after i) (element i))))))
(check-sat)
