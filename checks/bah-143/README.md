# Generate pure byte maps and decimal parsers for fixed widths

The first library profile provides mapN for widths 1–256 and reusable decimal helpers for one through nine digits. Run the generator with a width and prepend its stdout to the application. These are pure functions with explicit signatures. Decimal returns 4294967295 for an invalid digit, outside every valid nine-digit result. Larger widths have no decimal parser.

For pure total byte functions f and g, each component of map g (map f b) equals g(f(b[i])) by substitution at index i. There are no other observable effects under those assumptions. The executable law checks two concrete callbacks at every input byte and every position for widths 1, 3 and 8. It also compiles width 256. The proof does not quantify over functions.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-143/run` from the project root.
