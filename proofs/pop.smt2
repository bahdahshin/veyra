; Manual translation of proofs/pop.x86_64, normal SysV return.
; Math integers, with explicit obligations for every scaled address.
(set-logic ALL)
(define-fun limit () Int 18446744073709551616)
(define-fun region ((a Int) (n Int)) Bool
  (and (> a 0) (= (mod a 8) 0) (<= (+ a n) limit)))
(define-fun apart ((a Int) (n Int) (b Int) (m Int)) Bool
  (or (<= (+ a n) b) (<= (+ b m) a)))

; The live vector allocation, exclusive receiver and fresh result slot.
(declare-const base Int)
(declare-const receiver Int)
; Caller frame after its prologue. The parser and vector predate this frame.
(declare-const ty Bool)
(declare-const rsp Int)
(define-fun frame () Int (ite ty 296 1144))
(define-fun out () Int (+ rsp (ite ty 96 128)))
(declare-const capacity Int)
(declare-const len Int)
(declare-const i Int)
(define-fun size () Int (* 40 capacity))
(assert (and (<= 0 i) (< i len) (<= len capacity)
             (< size 9223372036854775808)))
(assert (and (region base size) (region receiver 32) (region rsp frame)
             (apart base size receiver 32) (apart base size rsp frame)
             (apart receiver 32 rsp frame)))

; An address with a different origin is insufficient even if numerically equal.
(declare-datatypes () ((Origin Tokens Receiver Result Exposed)
                       (Ptr (ptr (origin Origin) (addr Int)))))
(define-fun offset ((p Ptr) (d Int)) Ptr (ptr (origin p) (+ (addr p) d)))
(define-fun inside ((p Ptr) (n Int) (owner Ptr) (extent Int)) Bool
  (and (= (origin p) (origin owner)) (<= (addr owner) (addr p))
       (<= (+ (addr p) n) (+ (addr owner) extent))))
(define-fun r14 () Ptr (ptr Receiver receiver))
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
  (region out 40) (<= rsp out) (<= (+ out 40) (+ rsp frame))
  (apart base size out 40) (apart receiver 32 out 40)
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
