BEGIN {
    if (kind == "width") {print "fn f(x:[u8;" n "])->u8{get(x,0)}"; exit}
    if (kind == "cases") {
        printf "proof p("
        for (i=1;i<=n;i++) printf "%sb%d:bool",i==1?"":",",i
        print "){true}"
        exit
    }
    printf "fn main()->u32{"
    for (i=0;i<n;i++) {
        if (kind=="bindings") printf "let b%d=1;",i
        if (kind=="groups") printf "("
    }
    printf "1"
    for (i=0;i<n;i++) {
        if (kind=="groups") printf ")"
        if (kind=="chain") printf "+1"
    }
    print "}"
}
