# Pinned rustc human-readable MIR. Record each terminator and assumed callee.
function fail(msg){print name,block,msg > "/dev/stderr"; bad=1; exit 1}
/^fn (lex|compile|same_file|run)\(/ {
    name=$2; sub(/\(.*/, "", name)
    if (++seen[name]!=1) fail("duplicate function")
    next
}
!name {next}
/^    bb[0-9]+/ {
    block=$1; sub(/:$/, "", block)
    if (++defined[block]!=1) fail("duplicate block")
    if (/\(cleanup\)/) cleanup[block]=1
    next
}
/^}/ {
    if (!defined["bb0"] || !ret) fail("missing entry or return")
    for (b in defined) if (!exit_seen[b]) fail("unclassified terminator " b)
    for (dst in target) if (!(dst in defined)) fail("unresolved block " dst)
    for (dst in exceptional) if (!(dst in cleanup)) fail("unwind into ordinary block " dst)
    print "summary",name,length(defined),"blocks",length(cleanup),"cleanup",ret,"returns"
    name=block=""; ret=0
    delete defined; delete target; delete cleanup; delete exceptional; delete exit_seen
    next
}
block && (/ -> / || /^        (return|resume|unreachable|terminate.*);$/) {
    if (++exit_seen[block]!=1) fail("multiple terminators")
    if (/^        return;/) ret++
    kind="control"
    if (/ -> / && !/^        (goto |switchInt|assert\()/) kind="assumed-operation"
    print name,block,kind,$0
    edges=$0
    if (!sub(/^.* -> /,"",edges)) next
    if (match(edges,/unwind: bb[0-9]+/)) exceptional[substr(edges,RSTART+8,RLENGTH-8)]=1
    while(match(edges,/bb[0-9]+/)){
        target[substr(edges,RSTART,RLENGTH)]=1
        edges=substr(edges,RSTART+RLENGTH)
    }
}
END {if (bad || name || length(seen)!=4) exit 1}
