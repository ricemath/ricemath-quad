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
