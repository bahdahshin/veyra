; For all admissible lengths and source u32 indices, reaching the read
; implies the zero-extended usize offset is in the exact payload.
(set-logic QF_BV)
(declare-const n (_ BitVec 32))
(declare-const i (_ BitVec 32))
(assert (bvuge n (_ bv1 32)))
(assert (bvule n (_ bv256 32)))
(assert (not (bvuge i n)))
(assert (bvuge ((_ zero_extend 32) i) ((_ zero_extend 32) n)))
(check-sat)
