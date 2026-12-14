package nbody

import (
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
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

func readLocal(t *testing.T, name string) string {
	t.Helper()
	root, err := os.OpenRoot(".")
	require(t, err == nil, "cannot open the folder")
	defer func() {
		if cerr := root.Close(); cerr != nil {
			t.Errorf("cannot close the folder: %v", cerr)
		}
	}()
	f, err := root.Open(name)
	require(t, err == nil, "cannot read "+name)
	defer func() {
		if cerr := f.Close(); cerr != nil {
			t.Errorf("cannot close %s: %v", name, cerr)
		}
	}()
	data, err := io.ReadAll(f)
	require(t, err == nil, "cannot read "+name)
	return string(data)
}

// firstExample returns the first marked part of example_test.go and the lines of its output.
func firstExample(t *testing.T) (code string, out []string) {
	t.Helper()
	src := readLocal(t, "example_test.go")
	m := regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end`).FindStringSubmatch(src)
	require(t, m != nil, "no marked part in example_test.go")
	raw := strings.Split(strings.TrimRight(m[1], "\n"), "\n")
	lines := make([]string, 0, len(raw))
	for _, l := range raw {
		lines = append(lines, strings.TrimPrefix(l, "\t"))
	}
	_, after, _ := strings.Cut(src, m[0])
	_, rest, ok := strings.Cut(after, "// Output:\n")
	require(t, ok, "no output comment in example_test.go")
	rest, _, _ = strings.Cut(rest, "\n}\n")
	for _, l := range strings.Split(rest, "\n") {
		out = append(out, strings.TrimPrefix(strings.TrimSpace(l), "// "))
	}
	return strings.Join(lines, "\n"), out
}

func fenced(t *testing.T, doc, lang string) string {
	t.Helper()
	_, rest, ok := strings.Cut(doc, "```"+lang+"\n")
	require(t, ok, "README.md has no "+lang+" block")
	block, _, _ := strings.Cut(rest, "\n```")
	return block
}

// Given go/README.md, when read, then it has the sections in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	doc := readLocal(t, "README.md")
	pos := 0
	for _, h := range []string{
<<<<<<< HEAD
		"# nbody, for Go\n", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)",
		"## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
=======
		"# nbody\n", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)",
		"## Install\n", "## Example\n", "## Functions\n", "## Errors\n", "## Accuracy\n", "## Versions\n", "## Documentation\n", "## License\n",
>>>>>>> origin/dev-001
	} {
		i := strings.Index(doc[pos:], h)
		require(t, i >= 0, "README.md lacks or misorders "+strings.TrimSpace(h))
		pos += i + len(h)
	}
}

// Given go/README.md and example_test.go, when compared, then the code and output are the same.
func TestReadmeHoldsTheExample(t *testing.T) {
	doc := readLocal(t, "README.md")
	code, out := firstExample(t)
	prog := ""
	for _, ex := range pageExamples(t, doc, "go") {
		if strings.HasPrefix(ex.code, "package main") {
			prog = ex.code
			break
		}
	}
	codeLines := strings.Split(code, "\n")
	indented := make([]string, 0, len(codeLines))
	for _, l := range codeLines {
		indented = append(indented, "\t"+l)
	}
	require(t, strings.Contains(prog, "func main() {\n"+strings.Join(indented, "\n")+"\n}"), "README.md lacks the example code:\n"+code)
	have := strings.Split(fenced(t, doc, "text"), "\n")
	for i, w := range out {
		require(t, i < len(have) && have[i] == w, "README.md output line "+strconv.Itoa(i+1)+" differs from "+w)
	}
	require(t, len(have) == len(out), "README.md output line count differs")
}

// Given the documents of go/, when the links are read, then each is https or a relative existing file.
func TestDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, f := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("`[^`\n]*`").ReplaceAllString(readLocal(t, f), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target, _, _ := strings.Cut(m[1], "#")
			if target == "" || strings.HasPrefix(target, "https://") {
				continue
			}
			_, err := os.Stat(target)
			require(t, !strings.Contains(target, ":") && err == nil, f+": bad link "+m[1])
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version equals Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	doc := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	require(t, m != nil, "no version heading")
	require(t, m[1] == Version, "top version "+m[1]+" differs from "+Version)
	require(t, strings.Contains(doc, "go/v"+Version), "tag form missing")
}

// Given the files of go/, when read, then none names a replace line for the module or the old path.
func TestNoReplaceLine(t *testing.T) {
	banned := []string{"replace " + "ricemath.com/nbody", "github.com/ricemath/ricemath-nbody-rust" + "/go"}
	err := filepath.WalkDir(".", func(p string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		for _, b := range banned {
			require(t, !strings.Contains(readLocal(t, p), b), p+" names "+b)
		}
		return nil
	})
	require(t, err == nil, err)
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
