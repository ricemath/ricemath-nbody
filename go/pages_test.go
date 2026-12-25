package nbody

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// exampleBlock is one code block of a page and the output block after it.
type exampleBlock struct{ code, out string }

// pageExamples returns the code and output pairs of one language in a page. A pair is a code block
// that is followed by a text block, with only blank lines or a comment line between them.
func pageExamples(t *testing.T, page, lang string) []exampleBlock {
	t.Helper()
	type fence struct {
		lang, body string
		start, end int
	}
	var blocks []fence
	lines := strings.Split(page, "\n")
	for i := 0; i < len(lines); i++ {
		if !strings.HasPrefix(lines[i], "```") {
			continue
		}
		j := i + 1
		for j < len(lines) && lines[j] != "```" {
			j++
		}
		blocks = append(blocks, fence{strings.TrimPrefix(lines[i], "```"), strings.Join(lines[i+1:j], "\n"), i, j})
		i = j
	}
	var out []exampleBlock
	for k := 0; k+1 < len(blocks); k++ {
		code, next := blocks[k], blocks[k+1]
		if code.lang != lang || next.lang != "text" {
			continue
		}
		between := strings.TrimSpace(strings.Join(lines[code.end+1:next.start], "\n"))
		if between == "" || (strings.HasPrefix(between, "<!--") && strings.HasSuffix(between, "-->")) {
			out = append(out, exampleBlock{code: code.body, out: next.body})
		}
	}
	return out
}

// runGoProgram runs a main package of the module in a temporary module and returns its output.
func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	here, err := os.Getwd()
	require(t, err == nil, "cannot find the folder")
	require(t, os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600) == nil, "cannot write main.go")
	mod := "module docrun\n\ngo 1.24\n\nrequire ricemath.com/nbody v0.0.0\n\n" + "re" + "place ricemath.com/nbody => " + here + "\n"
	require(t, os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600) == nil, "cannot write go.mod")
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	require(t, cmd.Run() == nil, "go run failed: "+stderr.String())
	return strings.TrimRight(stdout.String(), "\n")
}

// Given the example programs of go/README.md, when each one runs, then its output is the block after it.
func TestReadmeProgramsPrintTheirOutput(t *testing.T) {
	n := 0
	for _, ex := range pageExamples(t, readLocal(t, "README.md"), "go") {
		if !strings.HasPrefix(ex.code, "package main") {
			continue
		}
		n++
		require(t, runGoProgram(t, ex.code+"\n") == ex.out, "program "+strconv.Itoa(n)+" prints other text than the page")
	}
	require(t, n >= 2, "the quick start needs a result program and an error program")
}

// Given the function examples of go/README.md, when all run in one program, then each output is the block after it.
func TestReadmeFunctionExamplesPrintTheirOutput(t *testing.T) {
	var snippets []exampleBlock
	for _, ex := range pageExamples(t, readLocal(t, "README.md"), "go") {
		if !strings.HasPrefix(ex.code, "package main") {
			snippets = append(snippets, ex)
		}
	}
	require(t, len(snippets) == 44, "expected one example for each of the 44 functions, found "+strconv.Itoa(len(snippets)))
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\tnbody \"ricemath.com/nbody\"\n)\n\n")
	for i, ex := range snippets {
		src.WriteString("func ex" + strconv.Itoa(i) + "() {\n\t" + strings.ReplaceAll(ex.code, "\n", "\n\t") + "\n}\n\n")
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		src.WriteString("\tfmt.Println(\"=== " + strconv.Itoa(i) + "\")\n\tex" + strconv.Itoa(i) + "()\n")
	}
	src.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(runGoProgram(t, src.String())+"\n", -1)[1:]
	require(t, len(parts) == len(snippets), "output count differs")
	for i, ex := range snippets {
		require(t, strings.TrimRight(parts[i], "\n") == ex.out, "example "+strconv.Itoa(i)+" prints other text than the page:\n"+ex.code)
	}
}

// functionOutputs maps each function heading of a page to the output of its example.
func functionOutputs(t *testing.T, page, lang string) map[string]string {
	t.Helper()
	got := map[string]string{}
	for _, sec := range strings.Split(page, "\n### `")[1:] {
		name, rest, _ := strings.Cut(sec, "`")
		// A "## " heading ends the section: its examples belong to no function.
		rest, _, _ = strings.Cut(rest, "\n## ")
		ex := pageExamples(t, rest, lang)
		if len(ex) > 0 {
			got[strings.ToLower(strings.ReplaceAll(name, "_", ""))] = ex[0].out
		}
	}
	return got
}

// Given the Perl page, when its example output is compared with the Go replay of the same call, then both are the same.
func TestPerlPageExamplesMatchGoReplay(t *testing.T) {
	goOut := functionOutputs(t, readLocal(t, "README.md"), "go")
	perlOut := functionOutputs(t, readText(t, "docs/perl.md"), "perl")
	require(t, len(perlOut) == 44 && len(goOut) == 44, strconv.Itoa(len(perlOut))+"/"+strconv.Itoa(len(goOut))+" each page needs 44 function examples")
	for name, want := range goOut {
		require(t, perlOut[name] == want, "Perl example of "+name+" differs from the Go replay")
	}
}
