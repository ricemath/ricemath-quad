package quad

import (
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestCatalog(t *testing.T) {
	maxRatio := 0.0
	for _, suffix := range []string{"", "_f32"} {
		path := "../tests/fixtures/problems" + suffix + ".tsv"
		ps, err := catalog.ReadProblems(path)
		ruleCheck(t, err == nil, "%v", err)
		table, err := fixture.Read(path)
		ruleCheck(t, err == nil, "%v", err)
		ruleCheck(t, len(ps) == 82, "problems: %d", len(ps))
		seen := make(map[string]bool)
		families := make(map[string]bool)
		for i, p := range ps {
			row := table.Rows[i]
			params, e := fixture.Floats(row[2])
			want := catalog.Problem{ID: row[0], Family: row[1], Class: row[5], Params: params, A: ruleNumber(t, row[3]), B: ruleNumber(t, row[4]), O: ruleNumber(t, row[7]), L1: ruleNumber(t, row[9]), NF: ruleNumber(t, row[10]), Hard: row[6] == "1", EndsFinite: row[11] == "1"}
			ruleCheck(t, e == nil && !seen[p.ID] && catalog.Known(p.Family) && reflect.DeepEqual(p, want), "metadata: %+v %v", p, e)
			seen[p.ID], families[p.Family] = true, true
			for _, probe := range strings.Split(row[12], ",") {
				v := strings.Split(probe, ":")
				ruleCheck(t, len(v) == 3, "%s", probe)
				got := catalog.F(p.Family, p.Params, ruleNumber(t, v[0]))
				if suffix != "" {
					got = float64(float32(got))
				}
				ratio := math.Abs(got-ruleNumber(t, v[1])) / ruleNumber(t, v[2])
				maxRatio = math.Max(maxRatio, ratio)
				ruleCheck(t, ratio <= 1, "%s%s probe %s: %g tolerance units", p.ID, suffix, probe, ratio)
			}
		}
		ruleCheck(t, !(len(families) != 25 || catalog.Known("unknown") || catalog.Known("")), "families")
	}
	t.Logf("largest probe error: %.17g tolerance units", maxRatio)
}
