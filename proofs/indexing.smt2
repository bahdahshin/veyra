; One generated get after both operands have returned. A live [u8; N]
; occupies N consecutive initialized bytes in this 64-bit address space.
(set-logic QF_AUFBV)
(declare-const n (_ BitVec 32))
(declare-const i (_ BitVec 32))
(declare-const base (_ BitVec 64))
(declare-const memory (Array (_ BitVec 64) (_ BitVec 8)))
(define-fun widen ((v (_ BitVec 32))) (_ BitVec 64) ((_ zero_extend 32) v))
(define-fun length () (_ BitVec 64) (widen n))
(define-fun last () (_ BitVec 64) (bvadd base (bvsub length (_ bv1 64))))
(assert (and (bvuge n (_ bv1 32)) (bvule n (_ bv256 32))))
(assert (and (distinct base (_ bv0 64)) (bvuge last base)))

; Emitter: compare before casting, abort on failure, otherwise read one byte.
(define-fun trap () Bool (bvuge i n))
(define-fun reads () Bool (not trap))
(define-fun offset () (_ BitVec 64) (widen i))
(define-fun address () (_ BitVec 64) (bvadd base offset))

; Specification: membership of the widened index in the array's half-open range.
(define-fun valid () Bool (bvult (widen i) length))
(define-fun expected () (_ BitVec 8) (select memory (bvadd base (widen i))))
; Non-vacuity at both edges and for the largest possible index.
(push)
(assert (and (= n (_ bv1 32)) (= i (_ bv0 32)) reads))
(check-sat)
(pop)
(push)
(assert (and (= n (_ bv256 32)) (= i (_ bv255 32)) reads))
(check-sat)
(pop)
(push)
(assert (and (= n (_ bv256 32)) (= i #xffffffff) trap))
(check-sat)
(pop)

; Array select is a mathematical lookup. Only a reached read has an
; address or value obligation. No target access is permitted on a trap.
(assert (not (and
  (= trap (not valid))
  (= reads valid)
  (=> reads (and
    (= offset (widen i))
    (bvult offset length)
    (bvuge address base)
    (bvule address last)
    (= (select memory address) expected))))))
(check-sat)
