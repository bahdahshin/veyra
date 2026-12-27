# Specify owned transfers and shared borrows for systems buffers

Profile v1 admits move, explicit copy, shared read-only slice and exclusive mutation. A move invalidates the source. Shared borrows can coexist and exclude mutation until last use. Exclusive borrows prohibit further access to the owner until last use. Checked reads return absence outside the extent. The wire value is an aligned-to-one C-layout wrapper of N bytes, index zero first. Transfer to native code consumes the owned wrapper and passes only the initialized array by value. Neither lifetimes nor slice pointers cross the ABI. No alignment beyond one is assumed.

The no_std Rust profile models these rules and exercises actual linked Veyra functions at widths 1 and 256. The ownership restriction applies at the Rust embedding API. Veyra itself still has immutable by-value arrays. Raw borrowed ABI calls, concurrent mutation and language borrow syntax are deferred.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-145/run` from the project root.
