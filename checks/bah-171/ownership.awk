# Check the ownership projection of lex's token vector on pinned rustc MIR.
function fail(reason){ print reason > "/dev/stderr"; bad=1; exit 1 }
function offer(b,s,    k){
    k=b SUBSEP s
    if (!(k in visited)) {visited[k]=1; q[++tail]=b; input[tail]=s}
}
/^fn lex\(/ { if (++found>1) fail("duplicate lex"); active=1; next }
!active {next}
/^}/ {active=0; next}
/^    bb[0-9]+/ {
    b=$1; sub(/:$/,"",b)
    if (++blocks[b]>1) fail("duplicate block")
    next
}
!b {next}
/_7([^0-9]|$)/ {
    if (/^        _7 = Vec::<Token>::new\(\) -> /) {event[b]="create"; creates++}
    else if (/^        drop\(_7\) -> /) {event[b]="drop"; drops++}
    else if (/^        _161 = move _7;$/) {event[b]="transfer"; transfers++}
    else if (/^        _(142|155) = &mut _7;$/) {event[b]="borrow"; borrows++}
    else fail("unknown owner use")
    if (++events[b]!=1) fail("combined events")
}
/Vec::<Token>::push\(/ {
    if (!/push\(move _142, move _143\)|push\(move _155, move _156\)/) fail("receiver")
    pushes++
    push[b]=1
}
/ -> |^        (return|resume|unreachable);$/ {
    if (++terms[b]!=1) fail("ambiguous terminator")
    if (/^        (return|resume);$/) {exits[b]=1; next}
    if (/^        unreachable;/) fail("unexplained unreachable")
    suffix=$0
    sub(/^.* -> /,"",suffix)
    if (/unwind continue/) escape[b]=1
    while(match(suffix,/bb[0-9]+/)){
        edge[b,++degree[b]]=substr(suffix,RSTART,RLENGTH)
        suffix=substr(suffix,RSTART+RLENGTH)
    }
}
END {
    if (bad) exit 1
    if (!found || active || creates!=1 || drops!=2 || transfers!=1 || borrows!=2 || pushes!=2) fail("owner inventory")
    offer("bb0",0)
    for (i=1;i<=tail;i++) {
        b=q[i]; live=input[i]
        if (!terms[b]) fail("missing block or terminator")
        if (event[b]=="create" && live) fail("leaked replacement")
        if (((event[b]!="" && event[b]!="create") || push[b]) && !live) fail("use after transfer")
        if (event[b]=="drop" || event[b]=="transfer") live=0
        if ((exits[b] || escape[b]) && live) fail("owner left live")
        if (!degree[b] && !exits[b]) fail("no successor")
        if (event[b]=="create") {
            if (!escape[b] || degree[b]!=1) fail("constructor edge")
            live=1
        }
        for (j=1;j<=degree[b];j++) offer(edge[b,j],live)
    }
    for (b in blocks) if (!visited[b,0] && !visited[b,1]) fail("unreached block")
    print "lex owner states checked",tail
}
