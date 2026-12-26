# LLVM DI integer properties default to zero when omitted.
function property(s, key,   part) {
    if (!match(s, key ": !?[0-9]+")) return 0
    part = substr(s, RSTART, RLENGTH)
    sub(/.*: !?/, "", part)
    return part + 0
}
function check(ok) { if (!ok) { failed = 1; exit 1 } }
function typecheck(id, name, size, align,   line) {
    line = types[id]
    check(line && index(line, "name: \"" name "\""))
    check(property(line, "size") == size && property(line, "align") == align)
}
function field(id, name, bits, alignment, start,   line) {
    line = members[id,name]
    check(line && property(line, "size") == bits)
    check(property(line, "align") == alignment && property(line, "offset") == start)
    return property(line, "baseType")
}
/^![0-9]+ = !DICompositeType\(/ {
    id = substr($1, 2) + 0
    types[id] = $0
    if (index($0, "name: \"Vec<u8, alloc::alloc::Global>\"")) { vec = id; found++ }
}
/^![0-9]+ = !DIDerivedType\(tag: DW_TAG_member,/ {
    split($0, quoted, "\"")
    members[property($0, "scope"), quoted[2]] = $0
}
END {
    check(found == 1)
    typecheck(vec, "Vec<u8, alloc::alloc::Global>", 192, 64)
    field(vec, "len", 64, 64, 128)
    raw = field(vec, "buf", 128, 64, 0)
    typecheck(raw, "RawVec<u8, alloc::alloc::Global>", 128, 64)
    inner = field(raw, "inner", 128, 64, 0)
    typecheck(inner, "RawVecInner<alloc::alloc::Global>", 128, 64)
    field(inner, "cap", 64, 64, 0)
    field(inner, "ptr", 64, 64, 64)
    allocator = field(inner, "alloc", 0, 8, 128)
    typecheck(allocator, "Global", 0, 8)
}
