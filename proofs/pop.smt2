; Manual translation of proofs/pop.x86_64, normal SysV return.
; Math integers, with explicit obligations for every scaled address.
(set-logic ALL)
(define-fun limit () Int 18446744073709551616)
(define-fun region ((a Int) (n Int)) Bool
  (and (> a 0) (= (mod a 8) 0) (<= (+ a n) limit)))
(define-fun apart ((a Int) (n Int) (b Int) (m Int)) Bool
  (or (<= (+ a n) b) (<= (+ b m) a)))

; Entry to ty or expr, BEFORE its prologue. SysV stack pointer includes
; the return address. Stack space below it is fresh and available.
(declare-const ty Bool)
(declare-const entry-sp Int)
(declare-const base Int)
(declare-const receiver Int)
(declare-const capacity Int)
(declare-const len Int)
(declare-const initial Int)
(define-fun size () Int (* 40 capacity))
(define-fun frame () Int (ite ty 296 1144))
(define-fun reserved () Int (+ 48 frame))
(define-fun low () Int (- entry-sp reserved))
(assert (and (<= 0 initial) (< initial len) (<= len capacity)
             (< size 9223372036854775808)))
(assert (and (= (mod entry-sp 16) 8) (<= (+ entry-sp 8) limit)
             (> low 0) (region base size) (region receiver 32)
             (apart base size receiver 32) (apart base size low reserved)
             (apart receiver 32 low reserved)))

; Six pushes at 00..09 then sub at 0a. No subsequent stack adjustment
; before either call except balanced normal calls.
(define-fun saved () Int (- entry-sp (* 6 8)))
(define-fun rsp () Int (- saved (ite ty 296 1144)))
(define-fun out () Int (+ rsp (ite ty 96 128)))
(define-fun first-token () Int (+ rsp (ite ty 256 368)))
(define-fun locals () Int (+ rsp (ite ty 176 256)))
(define-fun local-size () Int (ite ty 8 16))
(define-fun slot ((a Int) (n Int)) Bool
  (and (region a n) (<= rsp a) (<= (+ a n) saved)
       (apart a n base size) (apart a n receiver 32)))

; One inline pop and the successful expect calls. A conditional index
; store is modeled even when no store occurs (sticky EOF). Branches
; depending on text and depth are overapproximated by allowing all inputs.
(define-fun step ((j Int)) Int (ite (< (+ j 1) len) (+ j 1) j))
(define-fun first () Int (step initial))
(define-fun second () Int (step first))
(define-fun i () Int (ite ty (step second) second))
; An address with a different origin is insufficient even if numerically equal.
(declare-datatypes () ((Origin Tokens Receiver Result Exposed)
                       (Ptr (ptr (origin Origin) (addr Int)))))
(define-fun offset ((p Ptr) (d Int)) Ptr (ptr (origin p) (+ (addr p) d)))
(define-fun inside ((p Ptr) (n Int) (owner Ptr) (extent Int)) Bool
  (and (= (origin p) (origin owner)) (<= (addr owner) (addr p))
       (<= (+ (addr p) n) (+ (addr owner) extent))))
; ty+14 / expr+16: save incoming rsi. Each normal callee preserves
; r15, including expect (push +01, pop +18d). At +1b7/+ef7 copy back.
(define-fun incoming () Ptr (ptr Receiver receiver))
(define-fun r15 () Ptr incoming)
(define-fun pop-arg () Ptr r15)
(define-fun r14 () Ptr pop-arg)
(define-fun allocation () Ptr (ptr Tokens base))
; The inline path forms 5*j and scales by 8; expect uses 4*j + j.
; The only parser write at each step is the 8-byte index at offset 24.
(define-fun valid-step ((j Int)) Bool
  (let ((p (offset allocation (* 8 (+ (* j 4) j))))
        (idx (offset r15 24)))
    (and (<= 0 j) (< j len) (< (+ j 1) limit)
         (inside p 40 allocation (* 40 len))
         (= (mod (addr p) 8) 0)
         (inside idx 8 incoming 32)
         (apart (addr idx) 8 receiver 24)
         (apart (addr idx) 8 base size)
         (= (step j) (ite (= j (- len 1)) j (+ j 1))))))
(define-fun r12 () Ptr (ptr Result out))
; 0b..1e: length, index, bounds branch and load of Vec's pointer.
(define-fun r13 () Ptr (ptr Tokens base))
; 22..2e: two LEAs then pointer addition. 37 independently uses r13.
(define-fun rbp () Int (+ i (* 4 i)))
(define-fun scaled () Int (* 8 rbp))
(define-fun rsi () Ptr (offset r13 scaled))
(define-fun tail () Ptr (offset r13 (+ 24 (* 8 rbp))))
(define-fun token () Ptr (offset r13 (* 40 i)))
(define-fun next () Int (+ i 1))
(define-fun advance () Bool (< next len))
(define-fun index-slot () Ptr (offset r14 24))

; A shared reborrow freezes the token through its last read. Quantify
; implicitly over any byte written by clone to its output or fresh storage.
; Clone preserves the vector allocation and callee-saved registers.
(declare-const write-byte Int)
(assert (or (and (<= out write-byte) (< write-byte (+ out 24)))
            (and (<= 0 write-byte) (< write-byte limit)
                 (apart write-byte 1 base size)
                 (apart write-byte 1 receiver 32)
                 (apart write-byte 1 out 40))))
(define-fun preserves-borrow ((a Int) (n Int)) Bool
  (apart a n (addr token) 40))
(check-sat-assuming (ty))
(check-sat-assuming ((not ty)))
; A model of the negation would be a bad access or transition.
(assert (not (and
  ; Entry contract of pop, derived before checking its body.
  (= rsp low) (= (mod rsp 16) 0)
  (slot rsp 88) (slot first-token 40) (slot locals local-size)
  (slot out 40)
  (apart out 40 rsp 88) (apart out 40 first-token 40)
  (apart out 40 locals local-size)
  (apart rsp 88 first-token 40) (apart rsp 88 locals local-size)
  (apart first-token 40 locals local-size)
  (= pop-arg incoming)
  (valid-step initial) (valid-step first) (=> ty (valid-step second))
  (<= 0 i) (< i len)
  (= i (ite (< (+ initial (ite ty 3 2)) len)
            (+ initial (ite ty 3 2)) (- len 1)))
  (< i len) (< rbp limit) (< scaled limit) (< next limit)
  (inside token 40 r13 (* 40 len))
  (= rsi token) (= (mod (addr rsi) 8) 0)
  (inside rsi 24 token 40)
  (preserves-borrow write-byte 1)
  ; 37: read remaining fields through the saved parent, after clone returns.
  (inside tail 16 token 40) (= (addr tail) (+ (addr rsi) 24))
  ; 3d and 4b: result store and optional cursor store.
  (inside (offset r12 24) 16 r12 40)
  (preserves-borrow (+ out 24) 16)
  (=> advance (and (inside index-slot 8 r14 32)
                   (preserves-borrow (addr index-slot) 8)
                   (apart (addr index-slot) 8 out 40)))
  (= (ite advance next i) (ite (= i (- len 1)) i (+ i 1)))
  (< (ite advance next i) len))))
(check-sat)
