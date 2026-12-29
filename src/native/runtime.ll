; Linux x86-64 libc boundary. Ignore SIGPIPE so EPIPE follows the error path.
declare ptr @signal(i32, ptr)
declare i64 @write(i32, ptr, i64)
declare ptr @__errno_location()
declare void @_exit(i32) noreturn nounwind
@failure = private constant [29 x i8] c"veyra runtime: output failed\0A"

define internal i1 @write_all(i32 %fd, ptr %p, i64 %len) {
entry:
  br label %loop
loop:
  %i = phi i64 [0, %entry], [%next, %progress], [%i, %check]
  %done = icmp eq i64 %i, %len
  br i1 %done, label %ok, label %send
send:
  %at = getelementptr i8, ptr %p, i64 %i
  %left = sub i64 %len, %i
  %n = call i64 @write(i32 %fd, ptr %at, i64 %left)
  %positive = icmp sgt i64 %n, 0
  br i1 %positive, label %progress, label %error
progress:
  %next = add i64 %i, %n
  br label %loop
error:
  %zero = icmp eq i64 %n, 0
  br i1 %zero, label %failed, label %check
check:
  %ep = call ptr @__errno_location()
  %errno = load i32, ptr %ep
  %retry = icmp eq i32 %errno, 4
  br i1 %retry, label %loop, label %failed
failed:
  ret i1 false
ok:
  ret i1 true
}
define internal void @fatal(ptr %p, i64 %len) noreturn {
  call i1 @write_all(i32 2, ptr %p, i64 %len)
  call void @_exit(i32 1)
  unreachable
}
define internal void @output(ptr %p, i64 %len) {
  %ok = call i1 @write_all(i32 1, ptr %p, i64 %len)
  br i1 %ok, label %end, label %error
error:
  call void @fatal(ptr @failure, i64 29)
  unreachable
end:
  ret void
}
define internal void @decimal(i32 %x) {
entry:
  %buf = alloca [11 x i8], align 1
  %end = getelementptr i8, ptr %buf, i64 10
  store i8 10, ptr %end
  br label %digit
digit:
  %num = phi i32 [%x, %entry], [%q, %digit]
  %last = phi i64 [10, %entry], [%i, %digit]
  %i = sub i64 %last, 1
  %at = getelementptr i8, ptr %buf, i64 %i
  %q = udiv i32 %num, 10
  %r = urem i32 %num, 10
  %byte = trunc i32 %r to i8
  %ascii = add i8 %byte, 48
  store i8 %ascii, ptr %at
  %done = icmp eq i32 %q, 0
  br i1 %done, label %print, label %digit
print:
  %len = sub i64 11, %i
  call void @output(ptr %at, i64 %len)
  ret void
}
