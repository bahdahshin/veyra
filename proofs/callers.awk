# GNU objdump -r followed by -drw. Compute the normal predecessors of
# both pop calls, including all switch destinations. Pin the bytes and
# relocations of the slice and of the expect helper in the certificate.
function fail(msg) { print msg > "/dev/stderr"; bad=1; exit 1 }
function hex(s,    i,v) {
    if (s !~ /^[0-9a-f]+$/) fail("bad offset " s)
    for (i=1;i<=length(s);i++) v=v*16+index("0123456789abcdef",substr(s,i,1))-1
    return v+0
}
function edge(src,dst) { pred[dst]=pred[dst] " " src }
function finish(    i,j,k,a,n,p,head,last) {
    if (!fn) return
    if (fn!="6expect") {
        if (calls!=1 || indirect!=1) fail("unexpected control flow in " fn)
        # Reverse reachability. A call has only its normal fallthrough edge.
        queue[1]=site
        last=1
        for (head=1;head<=last;head++) {
            a=queue[head]
            if (a in live) continue
            live[a]=1
            n=split(pred[a],p," ")
            for (j=1;j<=n;j++) queue[++last]=p[j]
        }
        if (!("0" in live)) fail("missing entry for " fn)
    }
    print fn
    for (i=1;i<=count;i++) {
        k=order[i]
        if (fn=="6expect" || k in live) print k,record[k]
    }
    delete pred; delete live; delete order; delete record
    count=calls=indirect=fall=0
    fn=""
}
FNR==NR {
    if (/^RELOCATION RECORDS FOR \[.rodata.*6Parser(2ty|4expr)\]:/) {
        table=$0; sub(/^.*6Parser/,"",table); sub(/\]:$/,"",table)
    } else if (!NF) table=""
    else if (table && $1!="OFFSET") {
        if ($2!="R_X86_64_PC32" || $3 !~ ("^\\.text\\..*6Parser" table "\\+0x")) fail("bad table relocation")
        addend=$3; sub(/^.*\+0x/,"",addend)
        if (hex($1)!=4*entries[table]) fail("non-contiguous table")
        # Each PC-relative relocation subtracts its own place. Dispatch
        # adds the table base, so subtract the entry's byte offset.
        target[table,++entries[table]]=sprintf("%x",hex(addend)-hex($1))
    }
    next
}
/^[0-9a-f]+ </ || !NF {
    finish()
    if (/^0+ <_R.*5veyraNt.*6Parser(2ty|4expr|6expect)>:$/) {
        fn=$0; sub(/^.*6Parser/,"",fn); sub(/>:.*/,"",fn)
        if (++seen[fn]!=1) fail("duplicate " fn)
    }
    next
}
fn {
    fields=split($0,col,"\t")
    if (fields<3) fail("undecoded instruction")
    pc=$1; sub(/:$/,"",pc)
    bytes=col[2]; gsub(/ /,"",bytes)
    order[++count]=pc
    record[pc]=bytes
    for (j=4;j<=fields;j++) record[pc]=record[pc] " " col[j]
    if (fn=="6expect") next
    if (fall) edge(prev,pc)
    split(col[3],ins," ")
    op=ins[1]
    if (op ~ /^j/) {
        if (ins[2] ~ /^\*/) {
            indirect++
            for (j=1;j<=entries[fn];j++) {
                dst=target[fn,j]
                edge(pc,dst)
                record[pc]=record[pc] " " dst
            }
        } else edge(pc,ins[2])
    }
    if (/6Parser3pop-0x4$/) { site=pc; calls++ }
    fall=(op!="jmp" && op!="ret" && op!="ud2")
    prev=pc
}
END {
    if (bad) exit 1
    finish()
    if (!seen["2ty"] || !seen["4expr"] || !seen["6expect"] ||
        entries["2ty"]!=4 || entries["4expr"]!=6) fail("incomplete caller baseline")
}
