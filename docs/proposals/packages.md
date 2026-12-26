# Local package manifests and dependency resolution

[BAH-69](https://linear.app/bahdahshin/issue/BAH-69) defines the package
boundary for the [proposed module system](construction.md). Veyra 0.0.2
continues to compile one file at a time. Do not introduce a registry,
installer or implicit dependency discovery in this release. Adopt an
offline, explicitly enumerated local workspace when multiple packages
become available. This supports audited builds and makes dependency
changes visible in code review.

## Proposed files

The root Veyra.workspace contains an array of package directories.
Every member contains Veyra.toml. Both use UTF-8 TOML with the following
closed schema. These are proposed examples, not accepted CLI inputs.

```toml
format = 1
members = ["app", "bytes", "math"]
```

```toml
format = 1
name = "app"
version = "1.0.0"
language = "0.0.2"
kind = "executable"
root = "main.vy"
sources = ["main.vy", "report.vy"]

[dependencies]
bytes = "1.2.0"
math = "2.0.1"
```

The language string illustrates the exact version format. A compiler must
reject this example under 0.0.2 until the module extension has its own
language version. A library sets kind to `library` and has no entry-point
requirement. All fields except dependencies are mandatory.

* Each package name is a lowercase ASCII letter followed by lowercase
  ASCII letters, digits or underscores. A version has three decimal u32
  components without leading zeroes except zero itself. Reject ranges,
  aliases, build metadata, URL sources, unrecognized keys and duplicate keys.
* Use relative slash-separated paths within the containing directory.
  Restrict components to ASCII identifier segments, plus the final .vy
  suffix on sources. Reject duplicate, case-folded alias, linked, escaped
  and nested member paths. Require the root to be listed in sources.
  Reject multiple module names for the same source. Read the validated
  bytes once for both verification and compilation.
* A dependency names exactly one library member. Only direct dependencies
  are importable. Resolve qualified public names against that package's
  module table. No implicit transitive visibility or dependency scripts.
  Require identical language versions for the first implementation.

## Resolve before checking

Reject duplicate identities across the workspace even for unreachable
members. Validate every declared edge against the member table. For each
requested root, visit dependency names in ascending ASCII order, processing
each dependency before its importer. A second visit to a completed node
reuses it. A visit to a node on the current path reports the cycle.
Check each reachable module once and retain all its proof obligations.
Unrelated packages provide no declarations to the build.

For example, if bytes and math both use base, the root above builds
base, bytes, math, app once each. If math requires base 2.0.0 but the
workspace provides 1.0.0, report the importing manifest and both versions.
Never silently update a requirement. A cycle app → bytes → app would also
violate the library-only edge restriction.

## Reproduction and invalidation

A future explicit lock command writes a canonical lock in resolution
order with exact versions, normalized paths, dependency edges and SHA-256
digests of each manifest and listed source, including private helpers.
Sort each source list by path. Record the workspace format, root, compiler
revision, target, language and feature selection separately in build
evidence. A locked build compares the entire recomputed lock before
emission. Missing, extra or changed inputs fail with the affected path.
Do not rewrite a lock on ordinary builds. Never reuse a proof solely on
the basis of a digest. Recheck the transitive source snapshot and reject
old single-file certificates for package-level claims.

## Executable resolver model

This reference operates on validated package tables. The loader is
responsible for schema, member uniqueness, path and kind checks. Run
`rustdoc --test --edition 2021 docs/proposals/packages.md` to check a
diamond, missing library, incompatible requirement and a cycle.

```rust
use std::collections::{BTreeMap, BTreeSet};
type Name = &'static str;
type Version = (u32, u32, u32);
type Table = BTreeMap<Name, (Version, BTreeMap<Name, Version>)>;
fn order(root: Name, table: &Table) -> Result<Vec<Name>, String> {
    let mut done = BTreeSet::new();
    let mut path = Vec::new();
    let mut result = Vec::new();
    let mut stack = vec![(root, false)];
    while let Some((name, leaving)) = stack.pop() {
        if leaving {
            assert_eq!(path.pop(), Some(name));
            done.insert(name);
            result.push(name);
            continue;
        }
        if done.contains(name) { continue }
        if path.contains(&name) {
            path.push(name);
            return Err(path.join(" -> "));
        }
        let (_, deps) = table.get(name).ok_or_else(|| format!("missing {name}"))?;
        path.push(name);
        stack.push((name, true));
        for (&dep, required) in deps.iter().rev() {
            let (provided, _) = table.get(dep).ok_or_else(|| format!("missing {dep}"))?;
            if provided != required {
                return Err(format!("{name} needs {dep} {required:?}, found {provided:?}"));
            }
            stack.push((dep, false));
        }
    }
    Ok(result)
}
let v = (1,0,0);
let mut table = Table::from([
    ("app", (v, BTreeMap::from([("math",v),("bytes",v)]))),
    ("bytes", (v, BTreeMap::from([("base",v)]))),
    ("math", (v, BTreeMap::from([("base",v)]))),
]);
assert_eq!(order("app",&table).unwrap_err(), "missing base");
table.insert("base", (v, BTreeMap::new()));
assert_eq!(order("app",&table).unwrap(), ["base","bytes","math","app"]);
table.get_mut("base").unwrap().1.insert("bytes", v);
assert_eq!(order("app",&table).unwrap_err(), "app -> bytes -> base -> bytes");
table.insert("base", ((2,0,0), BTreeMap::new()));
assert!(order("app",&table).unwrap_err().contains("bytes needs base"));
```
