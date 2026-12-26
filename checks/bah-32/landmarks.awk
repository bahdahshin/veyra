/^define .*ConvertVec6to_vec.*6Global.*ptr %s.0, i64 %s.1/ { active = 1; count++ }
active && /with_capacity_in.*\(i64 %s.1, i64 1, i64 1\)/ { alloc = NR }
active && /store i64 0, ptr %2, align 8/ { init = NR }
active && /icmp ugt i64 %s.1, 0/ { test = NR }
active && /%4 = mul nuw nsw i64 %s.1, 1/ { bytes = NR }
active && /@llvm.memcpy.p0.p0.i64\(ptr align 1 %_12, ptr align 1 %s.0, i64 %4, i1 false\)/ { copy = NR }
active && /store i64 %s.1, ptr %6, align 8/ { publish = NR }
/^}/ { active = 0 }
END {
    if (count != 1 || !(0 < alloc && alloc < init && init < test &&
        test < bytes && bytes < copy && copy < publish)) exit 1
}
