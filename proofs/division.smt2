; Unsigned division and remainder have mathematical integer semantics on
; nonnegative operands with a positive divisor. The zero path is separate.
(set-logic QF_NIA)
(declare-const a Int)
(declare-const b Int)
(define-fun modulus () Int MODULUS)
(assert (and (<= 0 a) (< a modulus) (< 0 b) (< b modulus)))
(define-fun q () Int (div a b))
(define-fun r () Int (mod a b))
(check-sat)
; Each result fits before masking. The two inequalities characterize
; floor(a/b) uniquely, independently of the SMT division operator.
(assert (not (and
  (<= 0 q) (< q modulus) (<= 0 r) (< r modulus)
  (<= (* b q) a) (< a (* b (+ q 1)))
  (= r (- a (* b q))) (< r b))))
(check-sat)
