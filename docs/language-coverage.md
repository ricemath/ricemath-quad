# Language coverage

Each language package calls every function of the C header. A function that a package does not call
has one line here with the language, the C function and the reason. The Kotlin and PHP tests read this table, and so does `tools/check_language_functions.py`.
A function that a language does not have yet, and that has no reason, is in
`tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A language with no gap has no file.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

| Language | C function | Reason |
|---|---|---|
| ada | code_name | Ada returns typed `Types.Error` values instead of C integer return codes; `Types.Message` formats the error. |
| ada | epsilon_limit | The epsilon table and its operations are private to the body of `Generic_Qags`; there is no public sequence-extrapolation API. |
| ada | gauss_legendre_order | the name is `Ricemath_Quad.Gauss_Legendre_Orders (Index)` (Ada indices start at 1). |
| ada | gauss_legendre_order_count | the name is `Ricemath_Quad.Gauss_Legendre_Orders'Length`. |
| ada | options_default | the name is `Types.Default_Options`. |
| ada | pair_points | the name is `Generic_Kronrod.Kronrod_Points (P)`. |
| csharp | code_name | return codes are not exposed as numbers, so no code needs a name |
| excel-xll | adaptive_simpson | a cell cannot hold a function callback |
| excel-xll | cauchy_pv | a cell cannot hold a function callback |
| excel-xll | cauchy_pv_infinite | a cell cannot hold a function callback |
| excel-xll | code_name | text lookup for callers of the C library; Excel shows its own error values |
| excel-xll | cubature | a cell cannot hold a function callback |
| excel-xll | epsilon_limit | takes a list of series terms, not a sample grid; no cell shape for its struct result |
| excel-xll | exp_sinh | a cell cannot hold a function callback |
| excel-xll | filon_cos | a cell cannot hold a function callback |
| excel-xll | filon_sin | a cell cannot hold a function callback |
| excel-xll | gauss_kronrod | a cell cannot hold a function callback |
| excel-xll | gauss_legendre | a cell cannot hold a function callback |
| excel-xll | gauss_legendre_order | table lookup for callers of the C library; no worksheet use |
| excel-xll | gauss_legendre_order_count | table lookup for callers of the C library; no worksheet use |
| excel-xll | ooura_cos | a cell cannot hold a function callback |
| excel-xll | ooura_sin | a cell cannot hold a function callback |
| excel-xll | options_default | setting helper for callers of the C library; a cell has no options struct |
| excel-xll | pair_points | table lookup for callers of the C library; no worksheet use |
| excel-xll | qag | a cell cannot hold a function callback |
| excel-xll | qagi | a cell cannot hold a function callback |
| excel-xll | qagp | a cell cannot hold a function callback |
| excel-xll | qags | a cell cannot hold a function callback |
| excel-xll | romberg | a cell cannot hold a function callback |
| excel-xll | sinh_sinh | a cell cannot hold a function callback |
| excel-xll | tanh_sinh | a cell cannot hold a function callback |
| excel-xll | tetrahedron_gauss | a cell cannot hold a function callback |
| excel-xll | tetrahedron_sym2 | a cell cannot hold a function callback |
| excel-xll | triangle_gauss | a cell cannot hold a function callback |
| excel-xll | triangle_sym2 | a cell cannot hold a function callback |
| excel-xll | version | library version text; the add-in file has its own version |
| excel | adaptive_simpson | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | cauchy_pv | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | cauchy_pv_infinite | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | cubature | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | exp_sinh | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | filon_cos | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | filon_sin | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | gauss_kronrod | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument; the result is also a record of value, error and rule data |
| excel | gauss_legendre | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | gauss_legendre_order | the function reads an index of the rule table compiled into the module; it is a helper of the callback rules, which a cell cannot call |
| excel | gauss_legendre_order_count | the function counts the rule table compiled into the module; it is a helper of the callback rules, which a cell cannot call |
| excel | ooura_cos | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | ooura_sin | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | options_default | the name is DEFAULTS |
| excel | pair_points | the function gives the point count of a Gauss-Kronrod pair for the callback rule gauss_kronrod, which a cell cannot call |
| excel | qag | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | qagi | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | qagp | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | qags | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | romberg | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | sinh_sinh | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | tanh_sinh | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | tetrahedron_gauss | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | tetrahedron_sym2 | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | triangle_gauss | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| excel | triangle_sym2 | the function takes an integrand, a callback; a cell holds a value and a custom function cannot receive a function as an argument |
| go | gauss_legendre_order | the name is GaussLegendreOrders, which returns the whole list |
| go | gauss_legendre_order_count | the name is GaussLegendreOrders, whose slice length is the count |
| go | options_default | the name is DefaultOptions |
| go | pair_points | the name is Pair.GaussPoints and Pair.KronrodPoints |
| perl | code_name | C helper for message text; Perl throws error classes |
| perl | gauss_legendre_order | C table helper; the order list is in the documentation |
| perl | gauss_legendre_order_count | C table helper; the order list is in the documentation |
| perl | pair_points | C table helper; the pair sizes are in the documentation |
| r | code_name | R builds its error text from the C code itself |
| r | pair_points | the pair argument takes the number of points itself |

No Kotlin line is needed now: the Kotlin package calls each function of the header.

No PHP line is needed now: the PHP package calls each function of the header.

No Swift line is needed now: the Swift package calls each function of the header.
