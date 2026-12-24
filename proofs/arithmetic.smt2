; Instantiate the same theorem for each operand width. The evaluator
; zero-extends to u64, wraps there, then masks using the result type.
(set-logic QF_BV)
(define-sort Word () (_ BitVec WIDTH))
(declare-const a Word)
(declare-const b Word)
(define-fun widen ((x Word)) (_ BitVec 64) ((_ zero_extend EXTRA) x))
(define-fun l () (_ BitVec 64) (widen a))
(define-fun r () (_ BitVec 64) (widen b))
(define-fun narrow ((v (_ BitVec 64))) (_ BitVec 64) (bvand v MASK))
; Operator tags 0..4 stand for +, -, *, /, % respectively.
(declare-const op (_ BitVec 3))
(assert (bvule op #b100))
(define-fun trap () Bool
  (and (or (= op #b011) (= op #b100)) (= r (_ bv0 64))))
; Show that both a failing case and a maximal input are in scope.
(push)
(assert (and (= op #b100) (= b (_ bv0 WIDTH))))
(check-sat)
(pop)
(push)
(assert (and (= l MASK) (= r MASK)))
(check-sat)
(pop)
; Compare widened Rust outcomes to native-width modular arithmetic.
(assert (not (and
  (= (narrow l) l)
  (= (narrow (bvadd l r)) (widen (bvadd a b)))
  (= (narrow (bvsub l r)) (widen (bvsub a b)))
  (= (narrow (bvmul l r)) (widen (bvmul a b)))
  (= trap (and (bvuge op #b011) (= b (_ bv0 WIDTH)))))))
(check-sat)
