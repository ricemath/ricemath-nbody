package nbody

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Rust")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-nbody-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("unexpected go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "mu", Reason: "must be finite"}
	missing := &NoValueError{Reason: "no finite value"}
	for _, tc := range []struct {
		value, sentinel, other error
		text                   string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input mu: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: no finite value"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.value)
		if !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) {
			t.Fatalf("wrong sentinel: %v", wrapped)
		}
		if tc.value.Error() != tc.text {
			t.Fatalf("wrong display: %v", tc.value)
		}
	}
	var gotInput *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInput) || *gotInput != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &gotValue) || *gotValue != *missing {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file    string
		rows    int
		columns string
	}{
		{"cases.tsv", 1638, "function case args system index error o scale k x"},
		{"cases_f32.tsv", 1638, "function case args system index error o scale k x"},
		{"systems.tsv", 17, "system n values"},
	} {
		table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", tc.file))
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.columns)) {
			t.Fatalf("unexpected table: %s", tc.file)
		}
		for i, col := range table.Columns {
			if table.Col(col) != i {
				t.Fatalf("missing column %s", col)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment only\n"} {
		path := filepath.Join(t.TempDir(), "table.tsv")
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("invalid table accepted")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("open error lost: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"0", "-2.5", "1e-30", "nan", "inf", "-inf"} {
		value, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("parse %q: %v", field, err)
		}
		if field == "nan" && !math.IsNaN(value) {
			t.Fatal("NaN lost")
		}
		if field == "inf" && !math.IsInf(value, 1) {
			t.Fatal("infinity lost")
		}
		if field == "-inf" && !math.IsInf(value, -1) {
			t.Fatal("negative infinity lost")
		}
		if field == "-2.5" && value != -2.5 {
			t.Fatal("finite value lost")
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing value rejected")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("bad number accepted")
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1,-2,3", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1, -2, 3}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); len(values) != 0 || err != nil {
		t.Fatal("missing list rejected")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("bad list %q accepted", field)
		}
	}
}
