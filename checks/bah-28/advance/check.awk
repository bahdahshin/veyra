# SSA names are pinned to the optimized clone wrapper.
NR == 1 && /^define .*@clone_bytes\(.*readonly align 8 .*dereferenceable\(24\) %input\)/ { header++; next }
/%(input|0|1)([^a-zA-Z0-9_.$-]|$)/ {
    uses++
    if ($0 == "  %0 = getelementptr inbounds nuw i8, ptr %input, i64 8") data++
    if ($0 == "  %1 = getelementptr inbounds nuw i8, ptr %input, i64 16") length_field++
    if (/^  %input.val = load ptr, ptr %0, align 8, !nonnull ![0-9]+, !noundef ![0-9]+$/) pointer++
    if (/^  %input.val1 = load i64, ptr %1, align 8, !noundef ![0-9]+$/) count++
}
END {exit !(header==1 && uses==4 && data==1 && length_field==1 && pointer==1 && count==1)}
