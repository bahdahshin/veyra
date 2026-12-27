# Bind four cursor gaps to release IR and checked byte-view contracts

Emit a separate classification for each missing entry without assigning a historical offset. For 589 and 590 the Global metadata check and optimized Vec clone access check establish the layout and lack of allocator-field reads in those wrappers. For 66 use valid UTF-8 and ordered endpoints within length. Cross-check every byte range of empty, ASCII and mixed-width strings with the compiled str::get wrapper, including empty suffixes. The IR must test continuation bytes at both endpoints.

For 591 bind the String clone symbol in the wrapper IR to its definition in the linked test and record the object identity. Assume the allocator returns fresh storage for nonempty copies and a legal empty representation for length zero. Only initialized bytes may be read. The check covers the wrappers and the pinned toolchain, not arbitrary optimizer transformations or the missing historical instructions.

Run `./dev build --offline --locked` and `checks/bah-139/run` from the repository root with the pinned toolchain on PATH.
