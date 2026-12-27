# Conditional transfer argument

Assume the pinned decoded byte sequences and SysV machine entry. Dispatch tests EDX with canonical boolean input. Zero branches to offset 13, returning SIL in AL. Otherwise RAX saves the callback address before EDI receives the zero-extended byte. The tail jump preserves the caller return address and stack.

Read saves DI to stack offsets 6 and 7 after pushing RAX. ESI above one branches to offset 20, passing line 2 and column 29 via EDI and ESI to the trap relocation. Otherwise EAX zero extends the index into RAX. Adding that index to offset 6 selects exactly the corresponding initialized little-endian byte. Pop restores stack height and does not clobber AL.

Copy saves RBX and preserves the output pointer in it. RSP+16 now points just past the original return address at the first by-value argument. EDX selects 256 bytes. With writable disjoint output, successful memcpy copies the complete representation. RBX supplies the returned destination and is then restored.
