FNR==NR {
    if (seen[$1]++) exit 1
    line[++count]=$0
    if ($2!="unresolved") want[$2,$3]=$4
    next
}
/^[0-9a-f]+ </ {
    fn=""
    if (/5veyraNt.*6Parser(3pop|6expect)>:$/) {
        fn=$0; sub(/.*6Parser/,"",fn); sub(/>:.*/,"",fn)
    }
    next
}
fn && /:\t/ {
    split($0,a,"\t")
    gsub(/[ :]/,"",a[1]); gsub(/ /,"",a[2])
    if ((fn,a[1]) in want) {
        if (want[fn,a[1]]!=a[2]) exit 1
        delete want[fn,a[1]]
    }
}
END {
    if (count!=11) exit 1
    for (k in want) exit 1
    for(i=1;i<=count;i++) print line[i]
}
