package nbody

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	require(t, err == nil, err)
	return string(data)
}

// Given the document and the example file, when compared, then the marked code and the output match.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, src := readText(t, "docs/go.md"), readText(t, "go/example_test.go")
	for _, m := range regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end`).FindAllStringSubmatch(src, -1) {
		raw := strings.Split(strings.TrimRight(m[1], "\n"), "\n")
		lines := make([]string, 0, len(raw))
		for _, l := range raw {
			lines = append(lines, strings.TrimPrefix(l, "\t"))
		}
		code := strings.Join(lines, "\n")
		require(t, strings.Contains(doc, "```go\n"+code+"\n```"), "document lacks the example code:\n"+code)
	}
	var want []string
	for _, f := range regexp.MustCompile(`(?s)func (ExampleKick|Example_errors)\(\).*?// Output:\n(.*?)\n}\n`).FindAllStringSubmatch(src, -1) {
		for _, l := range strings.Split(f[2], "\n") {
			want = append(want, strings.TrimPrefix(strings.TrimSpace(l), "// "))
		}
	}
	_, block, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	require(t, ok, "marker line missing")
	block = strings.TrimPrefix(block, "\n")
	block = strings.TrimPrefix(block, "```text\n")
	got, _, _ := strings.Cut(block, "\n```")
	have := strings.Split(got, "\n")
	for i, w := range want {
		require(t, i < len(have) && have[i] == w, "output line "+w+" differs from the document")
	}
	require(t, len(have) == len(want), "output line count differs")
}

// Given the document, when read, then it names every Go function.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readText(t, "docs/go.md")
	names := []string{
		"Kick", "Drift", "Add", "Sub", "Scale", "Dot", "Cross", "Norm", "Accelerations", "Energy", "Momentum", "AngularMomentum", "CenterOfMass", "ToCenterOfMassFrame",
		"MomentOfInertia", "MomentOfInertiaRate", "InertiaTensor", "Yoshida4", "TripleJump6", "TripleJump8", "Suzuki4", "Suzuki6",
		"ClosestPair", "LinearClosestApproach", "LinearCollisionTime", "MergePair", "ChangeoverWeight", "ChangeoverWeightDerivative", "MutualHillRadius",
		"ToJacobi", "FromJacobi", "KeplerDrift", "WisdomHolman", "LeapfrogKdk", "LeapfrogDkd", "LeapfrogKdkCompensated",
		"MinFreeFallTime", "MinCrossingTime", "HillRadius", "VirialRatio", "PairSemiMajorAxis", "PairEccentricity", "MinPairPeriod",
	}
	require(t, len(names) == 43, len(names))
	for _, n := range names {
		require(t, regexp.MustCompile("`"+n+"`").MatchString(doc), "document lacks "+n)
	}
}
