(set-logic QF_LIA)
(define-fun inv ((n Int) (done Int) (left Int)) Bool
  (and (>= done 0) (>= left 0) (= (+ done left) n)))
(define-fun owns ((lo Int) (hi Int) (i Int)) Bool (and (<= lo i) (< i hi)))
(define-fun safe-step ((n Int) (k Int) (r Int) (s Int)) Bool
  (and (> s 0) (< (- r s) r) (inv n (+ k s) (- r s))))
(define-fun legal-divisor ((d Int)) Bool (> d 0))
