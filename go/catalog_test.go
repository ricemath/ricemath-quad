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
		if err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if err != nil {
			t.Fatal(err)
		}
		if len(ps) != 82 {
			t.Fatalf("problems: %d", len(ps))
		}
		seen := make(map[string]bool)
		families := make(map[string]bool)
		for i, p := range ps {
			row := table.Rows[i]
			params, e := fixture.Floats(row[2])
			if e != nil || seen[p.ID] || p.ID != row[0] || !catalog.Known(p.Family) || p.Family != row[1] || !reflect.DeepEqual(p.Params, params) || p.A != ruleNumber(t, row[3]) || p.B != ruleNumber(t, row[4]) || p.Class != row[5] || p.Hard != (row[6] == "1") || p.EndsFinite != (row[11] == "1") || p.O != ruleNumber(t, row[7]) || p.L1 != ruleNumber(t, row[9]) || p.NF != ruleNumber(t, row[10]) {
				t.Fatalf("metadata: %+v %v", p, e)
			}
			seen[p.ID], families[p.Family] = true, true
			for _, probe := range strings.Split(row[12], ",") {
				v := strings.Split(probe, ":")
				if len(v) != 3 {
					t.Fatal(probe)
				}
				got := catalog.F(p.Family, p.Params, ruleNumber(t, v[0]))
				if suffix != "" {
					got = float64(float32(got))
				}
				ratio := math.Abs(got-ruleNumber(t, v[1])) / ruleNumber(t, v[2])
				maxRatio = math.Max(maxRatio, ratio)
				if !(ratio <= 1) {
					t.Errorf("%s%s probe %s: %g tolerance units", p.ID, suffix, probe, ratio)
				}
			}
		}
		if len(families) != 25 || catalog.Known("unknown") || catalog.Known("") {
			t.Fatal("families")
		}
	}
	t.Logf("largest probe error: %.17g tolerance units", maxRatio)
}
