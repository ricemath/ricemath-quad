// Package fixture reads the shared tab-separated quadrature fixtures.
package fixture

import (
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

// Table contains column names and data rows, without comment lines.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a table and rejects rows whose width differs from its header.
func Read(path string) (*Table, error) {
	file, err := os.Open(path) //nolint:gosec // Callers supply local fixture paths, including test temporary files.
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	reader := csv.NewReader(file)
	reader.Comma, reader.Comment = '\t', '#'
	reader.LazyQuotes = true
	columns, err := reader.Read()
	if err != nil {
		return nil, fmt.Errorf("fixture header: %w", err)
	}
	rows, err := reader.ReadAll()
	if err != nil && err != io.EOF {
		return nil, fmt.Errorf("fixture rows: %w", err)
	}
	return &Table{columns, rows}, nil
}

// Col returns the column index, or -1 if the column is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash denotes a missing value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a comma-separated list; a dash denotes no values.
func Floats(field string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, ",")
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, err
		}
		values[i] = v
	}
	return values, nil
}
