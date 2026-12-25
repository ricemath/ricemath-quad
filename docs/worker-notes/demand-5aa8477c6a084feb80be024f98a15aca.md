start: read AGENTS.md, survey matlab/ excel-xll/ cobol/ for missing fns
plan: matlab via tools/matlab/gen_mex.py NOT_OFFERED removal + mex_core.c support; then xll, cobol
matlab: gen_mex.py + mex_core.c done (13 fns generated); next docs/matlab.md, tests, build mex in bg
- 2026-12-25T22:29:44Z launcher: no commit for 60 s; 191 s elapsed. Files changed so far: docs/worker-notes/demand-5aa8477c6a084feb80be024f98a15aca.md, matlab/generated/+ricemath/+quad/cumulative_simpson_x.m, matlab/generated/+ricemath/+quad/cumulative_trapezoid.m, matlab/generated/+ricemath/+quad/cumulative_trapezoid_x.m, matlab/generated/+ricemath/+quad/integral_u_cov.m, matlab/generated/+ricemath/+quad/integral_u_with_common.m, matlab/generated/+ricemath/+quad/peak_area_with_baseline.m, matlab/generated/+ricemath/+quad/simpson_x.m, matlab/generated/+ricemath/+quad/simpson_x_u.m, matlab/generated/+ricemath/+quad/trapezoid_x_u.m, matlab/generated/+ricemath/+quad/trapezoid_xy_u.m, matlab/generated/+ricemath/+quad/weights_between.m.
matlab: mex builds, 13 fns work in octave; next: docs/matlab.md sections via /tmp/gendoc.py, tests test_sampled.m; then xll, cobol
matlab done: docs, test_sampled.m 6/6, mh clean. next excel-xll then cobol
xll: plan shapes vec_*/unc_* in xll.c, udf_list.h, harness tests vs C bits; 16:33 started; then cobol
