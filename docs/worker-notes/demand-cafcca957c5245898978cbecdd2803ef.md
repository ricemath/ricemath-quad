Investigate finite midpoint overflow in Gauss and Kronrod rules within the assigned scope.
Enable the existing regression and add large/reversed interval checks for both float widths.
Preserve ordinary-input operation ordering and fixture tolerances; run focused tests then the gate.
Enabled the midpoint regression with an interval-membership assertion; both rule implementations use overflowing sums. Checking scaled linear closed forms for all orders/pairs, including reversed and opposite-sign bounds.
Confirmed the enabled regression and new f32/f64 Gauss tests fail before the fix. Added shared interval geometry with overflow-only fallbacks; focused rule and verification tests are running.
