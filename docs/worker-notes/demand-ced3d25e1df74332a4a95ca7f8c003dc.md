Plan: add UDFs trapezoid_x (paired shape Q,Q) and simpson (sampled shape Q,B) via udf_list.h shape macros; add tests/replay.c (included by harness.c, since the gate compiles only harness.c) replaying R and S lines; export-row check for sampled f64 exports in the header.
Note: gate runs the producer without --perl-replay, so the file has S lines (same data) and no R lines; replay handles both.
