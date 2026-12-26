/^define .*6GlobalNt.*5clone5Clone5clone.*\(ptr %self\)/ {
    callee = $4
    sub(/\(.*/, "", callee)
    bodies++
    if (getline <= 0 || $0 != "start:") bad = 1
    if (getline <= 0 || $0 != "  ret void") bad = 1
    if (getline <= 0 || $0 != "}") bad = 1
}
/^define .*3VechE.*5clone5Clone5clone.*ptr align 8 %self\)/ {
    inside = 1
    callers++
}
inside && / = getelementptr inbounds i8, ptr %self, i64 16$/ {
    projection[$1] = NR
}
inside && /call void .*6GlobalNt.*5clone5Clone5clone/ {
    split($3, parts, "(")
    operand = $4
    sub(/\)$/, "", operand)
    target = parts[1]
    if (!projection[operand] || $4 != operand ")") bad = 1
    calls++
}
/^}/ { inside = 0 }
END {
    if (bad || bodies != 1 || callers != 1 || calls != 1 || target != callee) exit 1
}
